# Security

## Report a problem

Use [a private report](https://github.com/bitvieworg/bitview/security/advisories/new) on GitHub. Only you and the
maintainer can read it. Please don't open a public issue before a fix is out.

## What counts

- A request that crashes the server, stops it from answering others, or takes control of it.
- Wrong numbers served as if they were right, when someone can cause them.
- A leak of who asked for what. (What was asked is public on [the Logs page](https://bitview.space/logs/), never by whom.)
- Anything that lets a visitor write to the server or read its files.

Slowing a server down by sending it very many requests isn't one.

A number that is wrong for everyone, with nobody causing it, is a bug: open
[an issue](https://github.com/bitvieworg/bitview/issues) with the request and the right value.

## What to send

- The version (`bitviewd -V`), or the address if you saw it on bitview.space.
- The exact request or steps, what happened, and what should have.
- What someone could do with it.

Try it on your own copy, not on bitview.space. The [test chain](./CONTRIBUTING.md#the-check-a-change-must-pass) is
enough for most.

## Which versions get fixes

The latest release. Fixes aren't carried back to older ones, so updating is how you get them.

## What to expect

Each report is read and answered in the report itself: whether it holds, and what will be done. There is no promised
delay and no paid bounty. Once a fix is released, the report is published with your
name on it, or without if you prefer.
