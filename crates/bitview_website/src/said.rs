/// What the server says of one of Explorer's places, for the page to carry as served: asked at each request (`router`).
pub enum Said {
    /// In sentences, the first of which also opens the page's description; none for a page that goes as it is.
    /// `settled` while only a release changes them.
    Sentences { sentences: Vec<String>, settled: bool },
    /// Nothing is there: a 404.
    Nothing,
    /// It couldn't tell: the page goes as it is, and no cache keeps it.
    Unknown,
}

impl Said {
    /// Nothing to add to the page.
    pub const PLAIN: Self = Self::Sentences { sentences: Vec::new(), settled: true };
}
