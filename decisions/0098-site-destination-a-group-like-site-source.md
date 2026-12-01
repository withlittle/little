# 0098 — `site.destination`, a group like `site.source`

- Status: accepted
- Date: 2026-12-02
- Amends: [0080](./0080-settings-in-groups-under-site-and-page.md),
  [0088](./0088-leaving-files-out-of-the-source.md)

## Context
A site is built from one folder into another.
[0088](./0088-leaving-files-out-of-the-source.md) made the first a group,
`site.source`, with the folder as its `directory`, so the paths it leaves
out had somewhere to go. It kept the second a path, `site.destination`, as
`site.url` is an address. So the two folders, which a site sets together,
are written differently:

```yaml
site:
  source:
    directory: ./content
  destination: ./public
```

[0097](./0097-theme-and-plugins-beside-site-and-page.md) listed that among
what it left as it was. It also turned down a group, like `build`, for the
settings that say how little builds a site, as a rule that sorts settings
by what they're about has no end to its groups.

[0080](./0080-settings-in-groups-under-site-and-page.md) grouped little's
settings so a name could be guessed from the ones beside it. `site.url`
has no setting beside it that's written another way. `destination` has
`source`.

## Options considered
- **How the two are written alike:**
  - in a group of their own, `site.build`, each a path, with `exclude`
    beside them. But `exclude` no longer says which folder its paths are
    in, and `little serve` reads all three, though `site.serve` would be
    the group beside them. It's the group 0097 turned down;
  - or `destination` as a group, with its folder as `directory`: each
    folder keeps its own settings, though the destination has only one.
- **Or as they are:** a setting is a value until it needs a second, as
  0088 left `destination`.
- **`theme.source`:** a group too; or as it is, a path or a URL, which
  `directory` doesn't name.
- **`destination: ./public`, as it was written:** read as the folder; or
  not, as 0080 reads no form from before.

## Decision
- `site.destination` is a group, of `directory`, the folder a site is
  built into, which little sets to `./dist`:

  ```yaml
  site:
    source:
      directory: ./content
    destination:
      directory: ./public
  ```

  It's relative to the site's folder wherever it's set, or absolute, as
  before.
- little reads only its `directory`. Any other setting there reaches the
  theme, as most of `site` does.
- little reads no form from before. A path where the group goes stops the
  build, as any value there does.
- What names the setting by its group stays as it is: a plugin's `config`
  hook can't change `site.destination`, and an entry in `site.versions`
  can't set it. `wit/plugin.wit` doesn't change, so `little:plugin` stays
  0.2.1.
- `theme.source` stays a path or a URL, as a plugin's `wasm` is.
- No group holds the two folders: 0097's choice stands.
- No new crates.

## Consequences
- Whoever has written `source.directory` can guess `destination.directory`.
- Every `little.yml` that sets `destination` changes, so little's minor
  version rises, in the release that has 0097's change.
- A version from a ref builds as before, whatever the `little.yml` at its
  ref says of `destination`: only its `site.source` and
  `site.navigation.items` count, and nothing else in it is checked.
- `site.destination` is a group of one setting, with none waiting to join
  it.
- `source` still names three things, as 0097 noted: `site.source`,
  `theme.source`, and `page.source`.
- A theme can still set `site.destination`, as 0080 left it.
