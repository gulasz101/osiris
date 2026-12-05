# web-version Specification

## Purpose
The page says which build of Osiris it runs and links to the changelog, so a player can tell one
published build from another and read what changed between them.

## Requirements

### Requirement: The page shows which version runs and links to the changelog
The page SHALL show the build's name on the title screen, the loading screen and the in-game bar,
and the title screen SHALL link to the changelog, the releases page
`https://github.com/gulasz101/osiris/releases`.

The name SHALL be the newest release tag `vYYYY.MM.N` the checkout descends from, with
`-N-g<sha>` appended when the checkout is N commits past it, or
`<workspace version>+<sha>` when the checkout carries no release tag. The upstream engine tags
`v0.1.x` SHALL NOT name a build.

#### Scenario: a tagged build shows the tag
- GIVEN the checkout is at the commit tagged `v2026.12.1`, or three commits past it at commit
  `abc1234`
- WHEN the page is built and loaded
- THEN the title screen, the loading screen and the in-game bar say `Version v2026.12.1`, or
  `Version v2026.12.1-3-gabc1234`

#### Scenario: a checkout with no release tag
- GIVEN the checkout has no `v20*` tag and its workspace version is `0.1.17`, at commit
  `abc1234`
- WHEN the page is built and loaded
- THEN the version line says `Version 0.1.17+abc1234`

#### Scenario: the title screen links the changelog
- GIVEN the title screen is showing
- WHEN the player follows the changelog link
- THEN the releases page `https://github.com/gulasz101/osiris/releases` opens
