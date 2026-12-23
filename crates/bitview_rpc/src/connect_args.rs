use std::{
    collections::HashMap,
    env, fmt, fs,
    net::Ipv6Addr,
    path::{Path, PathBuf},
    process::Command,
};

use bitview_error::{Error, IoAt, Result};
use bitview_primitives::Chain;

use crate::{Auth, Client};

/// How to reach a Bitcoin Core node: its data directory, block files and RPC endpoint.
/// Unset fields fall back to Bitcoin Core's defaults; callers expand `~` themselves.
#[derive(Clone, Default, PartialEq)]
pub struct ConnectArgs {
    pub bitcoindir: Option<PathBuf>,
    pub blocksdir: Option<PathBuf>,
    pub rpcconnect: Option<String>,
    pub rpcport: Option<u16>,
    pub rpccookiefile: Option<PathBuf>,
    pub rpcuser: Option<String>,
    pub rpcpassword: Option<String>,
}

/// As derived, but the password never shows.
impl fmt::Debug for ConnectArgs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConnectArgs")
            .field("bitcoindir", &self.bitcoindir)
            .field("blocksdir", &self.blocksdir)
            .field("rpcconnect", &self.rpcconnect)
            .field("rpcport", &self.rpcport)
            .field("rpccookiefile", &self.rpccookiefile)
            .field("rpcuser", &self.rpcuser)
            .field("rpcpassword", &self.rpcpassword.as_ref().map(|_| "…"))
            .finish()
    }
}

impl ConnectArgs {
    /// Reads one command-line flag, given without its dashes, as `name=value` or with its value the next of `args`.
    pub fn read_flag(&mut self, flag: &str, args: &mut impl Iterator<Item = String>) -> Result<()> {
        let (name, value) = match flag.split_once('=') {
            Some((name, value)) => (name, value.to_owned()),
            None => (
                flag,
                args.next()
                    .ok_or_else(|| Error::Parse(format!("--{flag} requires a value")))?,
            ),
        };
        match name {
            "bitcoindir" => self.bitcoindir = Some(value.into()),
            "blocksdir" => self.blocksdir = Some(value.into()),
            "rpcconnect" => self.rpcconnect = Some(value),
            "rpcport" => {
                self.rpcport = Some(value.parse().map_err(|_| {
                    Error::Parse(format!("--rpcport: '{value}' is not a valid port"))
                })?);
            }
            "rpccookiefile" => self.rpccookiefile = Some(value.into()),
            "rpcuser" => self.rpcuser = Some(value),
            "rpcpassword" => self.rpcpassword = Some(value),
            other => return Err(Error::Parse(format!("unknown flag --{other}"))),
        }
        Ok(())
    }

    /// With what Bitcoin Core was told itself where nothing is given: the folder chosen in its Mac app, and what the
    /// `bitcoin.conf` of its folder says of its login, its port and its files. For a node that isn't found without: that
    /// file may be written for another place (a container's), or not be the one the node was started with. One on another
    /// machine isn't described by the files of this one.
    pub fn with_core_settings(mut self) -> Self {
        if self.rpcconnect.is_some() {
            return self;
        }
        let given = self.bitcoindir.clone();
        self.bitcoindir = self.bitcoindir.or_else(app_dir);
        let Some((chain, conf)) = self.bitcoin_dir().ok().and_then(|dir| bitcoin_conf(&dir)) else {
            return self;
        };
        let path = |key| conf.get(key).map(PathBuf::from);
        self.bitcoindir = given.or_else(|| path("datadir")).or(self.bitcoindir);
        self.blocksdir = self
            .blocksdir
            .or_else(|| Some(path("blocksdir")?.join(chain.subdir).join("blocks")));
        // (Mainnet's port is as good as none said: a second look that would be the first again isn't made.)
        self.rpcport = self.rpcport.or_else(|| {
            let port = conf.get("rpcport").and_then(|port| port.parse().ok()).unwrap_or(chain.rpc_port);
            (port != Chain::MAIN.rpc_port).then_some(port)
        });
        // One login, ours or its own: its password would go before our cookie.
        if self.rpccookiefile.is_none() && self.rpcuser.is_none() && self.rpcpassword.is_none() {
            self.rpccookiefile = path("rpccookiefile");
            self.rpcuser = conf.get("rpcuser").cloned();
            self.rpcpassword = conf.get("rpcpassword").cloned();
        }
        self
    }

    /// The node's data directory: `bitcoindir`, else Core's default under the home directory.
    fn bitcoin_dir(&self) -> Result<PathBuf> {
        self.bitcoindir
            .clone()
            .or_else(default_bitcoin_dir)
            .ok_or_else(|| {
                Error::NotFound("no home directory to find Bitcoin's in: set --bitcoindir".into())
            })
    }

    pub fn blocks_dir(&self, chain: &Chain) -> Result<PathBuf> {
        match &self.blocksdir {
            Some(dir) => Ok(dir.clone()),
            None => Ok(self.bitcoin_dir()?.join(chain.subdir).join("blocks")),
        }
    }

    fn address(&self) -> String {
        let host = self.rpcconnect.as_deref().unwrap_or("localhost");
        let port = self.rpcport.unwrap_or(Chain::MAIN.rpc_port);
        // An IPv6 address (`::1`) needs brackets before the port.
        if host.parse::<Ipv6Addr>().is_ok() {
            format!("[{host}]:{port}")
        } else {
            format!("{host}:{port}")
        }
    }

    /// The chain a default port names, before the node says its own; a custom port names none.
    pub fn chain(&self) -> Option<&'static Chain> {
        let port = self.rpcport.unwrap_or(Chain::MAIN.rpc_port);
        Chain::ALL.iter().find(|chain| chain.rpc_port == port)
    }

    /// Relative cookie paths are inside the chain's data directory, like `bitcoin-cli`'s. A default
    /// port names its chain; a custom one names none, so the data directory's own cookie comes
    /// first, as on mainnet, and else the one chain subdirectory holding one.
    fn cookie_path(&self) -> Result<PathBuf> {
        let relative = self
            .rpccookiefile
            .as_deref()
            .unwrap_or(Path::new(".cookie"));
        if relative.is_absolute() {
            return Ok(relative.to_owned());
        }
        let base = self.bitcoin_dir()?;
        if let Some(chain) = self.chain() {
            return Ok(base.join(chain.subdir).join(relative));
        }
        let own = base.join(relative);
        if own.is_file() {
            return Ok(own);
        }
        let mut cookies = Chain::ALL
            .iter()
            .map(|chain| base.join(chain.subdir).join(relative))
            .filter(|path| path.is_file());
        match (cookies.next(), cookies.next()) {
            (Some(_), Some(_)) => Err(Error::Parse(
                "several Core chains' cookies for a custom RPC port: set --rpccookiefile".into(),
            )),
            (cookie, _) => Ok(cookie.unwrap_or(own)),
        }
    }

    /// User and password when a password is set, else the cookie file when there is one
    /// (`bitcoin-cli`'s rule).
    fn auth(&self) -> Result<Option<Auth>> {
        Ok(match self.rpcpassword.as_deref() {
            Some(password) if !password.is_empty() => Some(Auth::UserPass(
                self.rpcuser.clone().unwrap_or_default(),
                password.to_owned(),
            )),
            _ => {
                let cookie = self.cookie_path()?;
                cookie.try_exists().at(&cookie)?.then_some(Auth::CookieFile(cookie))
            }
        })
    }

    /// A client for the node. Where there is no login for it, the node is asked without: its refusal tells one whose
    /// files are elsewhere from one that isn't there.
    pub fn client(&self) -> Result<Client> {
        let address = self.address();
        let url = format!("http://{address}");
        if let Some(auth) = self.auth()? {
            return Client::new(&url, auth);
        }
        let client = Client::new(&url, Auth::None)?;
        match client.chain() {
            Err(Error::RpcAuthFailed) => Err(Error::NotFound(format!(
                "Bitcoin Core runs at {address}, but its login isn't at {}: set bitcoindir to the folder it keeps its data in, or rpcuser and rpcpassword",
                self.cookie_path()?.display()
            ))),
            asked => asked.map(|_| client),
        }
    }
}

/// The chain `dir`'s `bitcoin.conf` chooses, and what it says for it, read as Core does: the chain's own section over
/// the lines before any, whose `rpcport` counts for mainnet alone; the first of two lines wins.
fn bitcoin_conf(dir: &Path) -> Option<(&'static Chain, HashMap<String, String>)> {
    let text = fs::read_to_string(dir.join("bitcoin.conf")).ok()?;
    let mut sections = HashMap::<&str, HashMap<String, String>>::new();
    let mut section = "";
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if let Some(name) = line.strip_prefix('[').and_then(|line| line.strip_suffix(']')) {
            section = name;
        } else if let Some((key, value)) = line.split_once('=') {
            // (`main.rpcport=…` before any section is `rpcport` in that one.)
            let (section, key) = key.split_once('.').unwrap_or((section, key));
            let said = sections.entry(section.trim()).or_default();
            said.entry(key.trim().into()).or_insert_with(|| value.trim().into());
        }
    }
    let mut every = sections.remove("").unwrap_or_default();
    let chosen = |chain: &&Chain| {
        let name = chain.network.to_core_arg();
        let switch = if name == "test" { "testnet" } else { name };
        every.get("chain").is_some_and(|chain| chain == name) || every.get(switch).is_some_and(|on| on == "1")
    };
    let chain = Chain::ALL.iter().find(chosen).unwrap_or(Chain::MAIN);
    if !chain.is_mainnet() {
        every.remove("rpcport");
    }
    every.extend(sections.remove(chain.network.to_core_arg()).unwrap_or_default());
    Some((chain, every))
}

/// The folder chosen in Bitcoin Core's Mac app, often on another disk, when it's there and isn't the default one.
fn app_dir() -> Option<PathBuf> {
    let settings = env::home_dir()?.join("Library/Preferences/org.bitcoin.Bitcoin-Qt.plist");
    if !settings.is_file() {
        return None;
    }
    let mut read = Command::new("plutil");
    let said = read.args(["-extract", "strDataDir", "raw"]).arg(settings).output().ok()?;
    let dir = PathBuf::from(String::from_utf8(said.stdout).ok()?.trim());
    (said.status.success() && dir.is_dir() && default_bitcoin_dir().as_ref() != Some(&dir)).then_some(dir)
}

/// Core's default data directory, under the home directory.
fn default_bitcoin_dir() -> Option<PathBuf> {
    let home = env::home_dir()?;
    Some(if env::consts::OS == "macos" {
        home.join("Library")
            .join("Application Support")
            .join("Bitcoin")
    } else {
        home.join(".bitcoin")
    })
}
