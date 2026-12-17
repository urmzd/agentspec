# Changelog

<!-- sr:release 0.22.0 -->
## 0.22.0 (2026-12-17)

### Features

- **usage**: price every text model on the OpenAI pricing page (#46) ([3ba754a](https://github.com/urmzd/anycontext/commit/3ba754aff0c003fb3d0d1a952f5ec5c983190749))

[Full Changelog](https://github.com/urmzd/anycontext/compare/v0.21.0...v0.22.0)


<!-- sr:release 0.21.0 -->
## 0.21.0 (2026-12-16)

### Features

- **usage**: price OpenAI models from the official pricing page (#45) ([53b55bb](https://github.com/urmzd/anycontext/commit/53b55bb007d481ba70dfa1323df6de1544475f7f))

[Full Changelog](https://github.com/urmzd/anycontext/compare/v0.20.0...v0.21.0)


<!-- sr:release 0.20.0 -->
## 0.20.0 (2026-12-16)

### Features

- **usage**: add usage command for cost, effort and call statistics (#44) ([92b2f43](https://github.com/urmzd/anycontext/commit/92b2f43a3e0c5917f25d7a5830eadc1bc747a256))

### Misc

- **cargo**: add crates.io keywords and categories for search (#43) ([66dc818](https://github.com/urmzd/anycontext/commit/66dc8180e688810ca02dffc362bda7489522d0fd))
- lead the showcase and crate descriptions with the anycontext tagline (#42) ([5302684](https://github.com/urmzd/anycontext/commit/5302684bfafe0fd70c8128399c645fa618eba75c))

[Full Changelog](https://github.com/urmzd/anycontext/compare/v0.19.0...v0.20.0)


<!-- sr:release 0.19.0 -->
## 0.19.0 (2026-12-16)

### Breaking

- rename agentspec to anycontext (#41) ([9f6ebed](https://github.com/urmzd/anycontext/commit/9f6ebede001aa8ee6fe18b27d8b642455b8afa76))

[Full Changelog](https://github.com/urmzd/anycontext/compare/v0.18.0...v0.19.0)


<!-- sr:release 0.18.0 -->
## 0.18.0 (2026-12-16)

### Features

- **session**: link subagent traces and correlate tool results (#40) ([8516926](https://github.com/urmzd/anycontext/commit/8516926190cb4ec14eb92b91a59ed4e5da549f1d))
- **project**: scaffold and check project guides from local evidence (#38) ([6838c3a](https://github.com/urmzd/anycontext/commit/6838c3aedb8b8338a5ceebccb6b2ca13f2d451d6))
- **session**: archive original traces and normalized JSON for portable handoffs (#39) ([d9e305c](https://github.com/urmzd/anycontext/commit/d9e305c1196ee80295d9f8bbc58d2ff5bc293d44))

### Misc

- **deps**: bump actions/checkout from 6 to 7 (#37) ([d80f799](https://github.com/urmzd/anycontext/commit/d80f7992c87f61771426c5b7e79e7748e62d6bf8))
- **release**: pin actions and keep caches out of the publishing job (#36) ([6cb638f](https://github.com/urmzd/anycontext/commit/6cb638f9d05ce9e0564b55bfcfb2d232282c23d9))
- **showcase**: recapture screenshots (#35) ([c4d60fd](https://github.com/urmzd/anycontext/commit/c4d60fd866fe52b54ab0cc65720262cabcbc8043))

[Full Changelog](https://github.com/urmzd/anycontext/compare/v0.17.0...v0.18.0)


## 0.17.0 (2026-11-21)

### Features

- **profile**: group skills and agents into profiles that can be turned off (#34) ([1ae34ed](https://github.com/urmzd/agentspec/commit/1ae34eda573dbd879100d51588f740ad3419a0fc))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.16.1...v0.17.0)


## 0.16.0 (2026-11-20)

### Features

- **transfer**: move skills and agents between tools within a project (#32) ([9d279a7](https://github.com/urmzd/agentspec/commit/9d279a7f87b96c7c213136c834c3aec5bd0db124))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.15.6...v0.16.0)


## 0.15.6 (2026-11-20)

### Bug Fixes

- **sync**: keep project resources project scoped; add explicit promote and transfer (#31) ([6f2cf74](https://github.com/urmzd/agentspec/commit/6f2cf746f8e4bfe6fc107f9e9036989b6ada743e))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.15.5...v0.15.6)


## 0.15.5 (2026-10-29)

### Bug Fixes

- **deps**: replace serde_yaml_ng with maintained serde_norway (#29) ([f046ee7](https://github.com/urmzd/agentspec/commit/f046ee7fc69e78a4f94e49510c1a3dcf0d1fb294))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.15.4...v0.15.5)


## 0.15.3 (2026-10-29)

### Bug Fixes

- **release**: build binaries from the bumped version (#26) ([4cd04d5](https://github.com/urmzd/agentspec/commit/4cd04d5a64d0c6458b41707dcedc874d71a68a5e))

### Misc

- move docs into the scaffold-docs layout (#27) ([8fdcfd0](https://github.com/urmzd/agentspec/commit/8fdcfd0eb06f7ee3657ff25e10f7e6817d83a050))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.15.2...v0.15.3)


## 0.15.2 (2026-10-27)

### Performance

- **session**: prefilter and parallelize session search (#25) ([58f4146](https://github.com/urmzd/agentspec/commit/58f414676ca6ad3bdf68a3c50c3e5499161805ab))

### Misc

- **readme**: align with fleet standard (#24) ([c078bff](https://github.com/urmzd/agentspec/commit/c078bff76522ea96c06e0defd8815a44bf930092))
- **release**: read the sr-releaser key from the release environment (#23) ([ae269cd](https://github.com/urmzd/agentspec/commit/ae269cdb9cd11e0f9d693cf81d34c8a819fade60))
- update model examples to current models (#21) ([ea34f71](https://github.com/urmzd/agentspec/commit/ea34f714f8b886436810a4ba7a138e8ef2664636))
- upgrade urmzd/sr action to v9 (#22) ([f90c5cd](https://github.com/urmzd/agentspec/commit/f90c5cd91b342219023374490990841fd8a6359c))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.15.1...v0.15.2)


## 0.15.1 (2026-09-12)

### Bug Fixes

- **agents**: render OpenCode metadata and preserve selected links (#20) ([b670e07](https://github.com/urmzd/agentspec/commit/b670e07ffceb16852f6443921c9a60eebf38d826))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.15.0...v0.15.1)


## 0.15.0 (2026-09-12)

### Features

- **tools**: add excluded_tools to stop linking into tools you never run (#19) ([f664b4c](https://github.com/urmzd/agentspec/commit/f664b4c3ff51c42d04a8943d053a28e30ce89c89))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.14.1...v0.15.0)


## 0.14.1 (2026-09-04)

### Bug Fixes

- bundle skills inside the published crate so cargo publish succeeds (#18) ([d0d10c8](https://github.com/urmzd/agentspec/commit/d0d10c820d4b7f5b9553fdc921618c8cda66a0c2))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.14.0...v0.14.1)


## 0.14.0 (2026-09-04)

### Features

- MCP dialect parity, session search, and a discoverable CLI (#17) ([f083e2d](https://github.com/urmzd/agentspec/commit/f083e2d1bbc79c60d0511b3be89a0a909a720cd2))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.13.0...v0.14.0)


## 0.13.0 (2026-07-20)

### Features

- copy-default linking, non-destructive adoption, and consistent MCP management (#16) ([af6a139](https://github.com/urmzd/agentspec/commit/af6a139002eda7624e85d9b53162273917508761))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.12.0...v0.13.0)


## 0.12.0 (2026-07-19)

### Features

- **showcase**: capture TUI demos from a sanitized seeded HOME ([1a488c1](https://github.com/urmzd/agentspec/commit/1a488c1d11566f8c05c99e896ddc910c6f009565))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.11.0...v0.12.0)


## 0.11.0 (2026-07-15)

### Features

- add fleet orchestration and session routing (#15) ([8854ae0](https://github.com/urmzd/agentspec/commit/8854ae0b04c6898338d917ad4688fff4d256a597))

### Misc

- bump GitHub Actions to Node 24 majors and switch app token to client-id ([0eb28c4](https://github.com/urmzd/agentspec/commit/0eb28c448ca4467424ac0f861028ffe08a96a9c5))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.10.2...v0.11.0)


## 0.10.2 (2026-06-09)

### Bug Fixes

- honor the JSON contract, add vendor conformance suite, correctness fixes, dep purge (#14) ([299c04f](https://github.com/urmzd/agentspec/commit/299c04ff3db9abfd033ebf8cff1f2bfe44832038))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.10.1...v0.10.2)


## 0.10.1 (2026-06-05)

### Refactoring

- **tui**: inherit terminal theme, link from preview, de-dupe demo, refresh docs (#13) ([0a92853](https://github.com/urmzd/agentspec/commit/0a92853732b4b5fb0ca24d0e7ef0a0bef68e010c))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.10.0...v0.10.1)


## 0.10.0 (2026-05-29)

### Features

- complete the roadmap (MCP store, permissions, session/memory sync, hooks, plugins, plans) (#12) ([c432830](https://github.com/urmzd/agentspec/commit/c4328304043d0d36b133cd9de0faa7a00f71c207))

### Misc

- **ci**: bump sr to v8, typed cargo workspace publisher, literal artifact paths ([2f5ac0e](https://github.com/urmzd/agentspec/commit/2f5ac0e3fedc7c78042afd2dfe8f60462046b594))
- **ci**: drop force input, move artifacts into sr.yaml ([64f2fb1](https://github.com/urmzd/agentspec/commit/64f2fb11c2df2e043198d77064c7f180409a809e))
- **community**: add GitHub community-health files ([33c4ca4](https://github.com/urmzd/agentspec/commit/33c4ca4d35e2c106fdc81889d29dff3fe8b6e48f))
- **fix**: standardize README format ([c7b30a5](https://github.com/urmzd/agentspec/commit/c7b30a5be07826263eca60ad930c25e0ae223357))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.9.4...v0.10.0)


## 0.9.4 (2026-04-19)

### Refactoring

- move cargo publish into sr hooks.post_release ([2caeca1](https://github.com/urmzd/agentspec/commit/2caeca1b2d01ffa4371d951fcf7ffc671a5c61f7))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.9.3...v0.9.4)


## 0.9.3 (2026-04-17)

### Bug Fixes

- **discover**: skip self-symlink replacement for in-place adopted kinds ([2b77842](https://github.com/urmzd/agentspec/commit/2b77842b0ce555351fdc0c658a76e6496804fe2e))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.9.2...v0.9.3)


## 0.9.2 (2026-04-17)

### Bug Fixes

- **ci**: resolve clippy errors on rust 1.95 ([b17074d](https://github.com/urmzd/agentspec/commit/b17074d29364ea470cacf6dd83801ccca680615c))
- correct install.sh path in README and merge info tab into tools ([a5a1c99](https://github.com/urmzd/agentspec/commit/a5a1c991c7043cb158a95a6a46de099d9edcbc22))

### Refactoring

- **tui**: merge Info tab into Tools tab (#11) ([c4e95ea](https://github.com/urmzd/agentspec/commit/c4e95eac3bce4c29fef311d42fbf152fed2e11d3))
- **tui**: merge Info tab into Tools tab ([d9bc310](https://github.com/urmzd/agentspec/commit/d9bc31099965f037ba58cdee647a1ef831c33dae))

### Misc

- **readme**: restructure showcase section with gif and screenshot ([a37f2c6](https://github.com/urmzd/agentspec/commit/a37f2c6964bfa5d7f255fa4c09570e2715709763))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.9.1...v0.9.2)


## 0.9.1 (2026-04-15)

### Bug Fixes

- **ci**: upgrade sr v4 to v7 so release artifacts are attached (#10) ([8352b83](https://github.com/urmzd/agentspec/commit/8352b8360d2c02cff939d7c18f6a9b9052294d0c))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.9.0...v0.9.1)


## 0.9.0 (2026-04-15)

### Features

- **tui**: add preview modal for viewing resource content (#9) ([bb37635](https://github.com/urmzd/agentspec/commit/bb3763594e37ae452e356315e74d157b1b439aa7))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.8.1...v0.9.0)


## 0.8.1 (2026-04-15)

### Bug Fixes

- **ci**: download artifacts outside checkout to avoid dirty tree (#8) ([ac61f1f](https://github.com/urmzd/agentspec/commit/ac61f1f70b288ea2a61f46c047febd24a05623f5))
- **ci**: simplify artifact download path (dirty tree check removed in sr) ([6dc2881](https://github.com/urmzd/agentspec/commit/6dc288128bf9ff4ad7592d3117cc890d68470601))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.8.0...v0.8.1)


## 0.8.0 (2026-04-13)

### Features

- add agentspec mcp subcommand for MCP server registration ([d7068ad](https://github.com/urmzd/agentspec/commit/d7068ada96739d4a305d02a784715e57f8321ced))

### Bug Fixes

- **ci**: download artifacts outside checkout to avoid dirty tree ([2ece5df](https://github.com/urmzd/agentspec/commit/2ece5df4ccf641c6bbb91b8098cb373a512e9427))
- correct Claude MCP path, update resources docs, remove stale hook ([59059ee](https://github.com/urmzd/agentspec/commit/59059eea74122655e4edea7c7a41d24d025e189e))

### Refactoring

- clean up mcp module formatting and use let-chains ([3aed573](https://github.com/urmzd/agentspec/commit/3aed573e85e9d357348a9e5f371fa917c68cfc09))

### Miscellaneous

- apply rustfmt formatting ([b152172](https://github.com/urmzd/agentspec/commit/b152172b27f2de59c3ba9b8d5b6ba174ed0731c8))
- migrate sr config and action to v4 ([f678e20](https://github.com/urmzd/agentspec/commit/f678e2015c33f2f1d86d601d802ecd6d76397d8f))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.7.2...v0.8.0)


## 0.7.2 (2026-04-12)

### Refactoring

- remove agentspec-provider crate ([b13ed54](https://github.com/urmzd/agentspec/commit/b13ed545ef82d19a7659ed88b8dfa9fda8824771))

### Miscellaneous

- **release**: clean up workflow and drop agentspec-provider publish ([1d241a5](https://github.com/urmzd/agentspec/commit/1d241a591a6c55f3a1f39616cd14aee6637c5d8e))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.7.1...v0.7.2)


## 0.7.1 (2026-04-09)

### Bug Fixes

- **ci**: remove --allow-dirty from cargo publish ([22beaf9](https://github.com/urmzd/agentspec/commit/22beaf9b9737e244fe7181f622bb7dfb5fae7228))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.7.0...v0.7.1)


## 0.7.0 (2026-04-09)

### Features

- **cli**: add agentspec-update dep and install.sh ([84a943c](https://github.com/urmzd/agentspec/commit/84a943c2a9e4618ca8ade81da7e1ca40feef7642))

### Bug Fixes

- **ci**: use --format json instead of --json in integration test ([d8bf307](https://github.com/urmzd/agentspec/commit/d8bf3071d676249bb6ac5473e81817e878f9c711))

### Refactoring

- **cli**: rename self-update to update, add version command ([83efa21](https://github.com/urmzd/agentspec/commit/83efa2119ea65359876baf474b20676ded2a48eb))

### Miscellaneous

- **cli**: reformat long function calls in main.rs ([cce15c0](https://github.com/urmzd/agentspec/commit/cce15c0bf943f21eb4c3169d6dd057ea767a2694))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.6.0...v0.7.0)


## 0.6.0 (2026-04-09)

### Features

- implement library crates for SDK and tooling ([d393859](https://github.com/urmzd/agentspec/commit/d3938594ab68aad717deafea92517210dd2b1582))

### Documentation

- update README and ROADMAP for v0.5.0 ([8ad9539](https://github.com/urmzd/agentspec/commit/8ad95392ffc3ae90b4fc3c357fd9b6e375bac6c5))

### Refactoring

- **link**: use guard clauses with && for condition chaining ([b5a2c38](https://github.com/urmzd/agentspec/commit/b5a2c38c4ff141889c880a5aaef85d4911fa08a7))
- **provider**: use #[derive(Default)] for config structs ([1e88d10](https://github.com/urmzd/agentspec/commit/1e88d104d6e6414014836095ad6dd15717121a2b))
- remove old source files from root after relocation to crates ([677d1d6](https://github.com/urmzd/agentspec/commit/677d1d69cf38a888d5733ba7a978e33e56f2f1e8))
- relocate source code to agentspec workspace crate ([c118cf1](https://github.com/urmzd/agentspec/commit/c118cf19b361e6c6753af06d35c35ec735e242c8))
- **tui**: update screens for modal-based rendering ([58ab20b](https://github.com/urmzd/agentspec/commit/58ab20be30d9f8b8e952672aeb8b0ad8d11b2769))
- **tui**: migrate from inline modals to modal enum dispatch ([e3e11ec](https://github.com/urmzd/agentspec/commit/e3e11ec76781e6a976f98228e00db6cf5915ab08))
- **tui**: introduce action and modal system ([5dbf117](https://github.com/urmzd/agentspec/commit/5dbf117ccb79572704566f3172bd27d7c259daa6))

### Miscellaneous

- **main,tui**: reformat action handling and ui logic ([dafc830](https://github.com/urmzd/agentspec/commit/dafc83044387188302b1dde8f81aff507e9bef7c))
- **cli,ui,update**: reformat function signatures and expressions ([6bc8419](https://github.com/urmzd/agentspec/commit/6bc8419a66d365a03ac6c2d58d259f30f8dec232))
- **provider**: reformat code for consistency ([c096c6e](https://github.com/urmzd/agentspec/commit/c096c6e202843dbcfe16c989e585676a34249b26))
- **build**: update cargo install path to reflect crate relocation ([bb1350d](https://github.com/urmzd/agentspec/commit/bb1350d3b9379209fb7b59770a163abe16a426e5))
- move resources documentation to docs directory ([3ef0236](https://github.com/urmzd/agentspec/commit/3ef023698c5b50b4e84d7e0e85ae6a3c6c6bb89b))
- **release**: implement ordered crate publishing for workspace ([27bd121](https://github.com/urmzd/agentspec/commit/27bd1213fc675132085cc61d8ed61bdd8d16b166))
- **workspace**: convert single crate to monorepo structure ([2caeb7f](https://github.com/urmzd/agentspec/commit/2caeb7fef2d89cfa05da30070e8395d2d1359535))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.5.0...v0.6.0)


## 0.5.0 (2026-04-08)

### Breaking Changes

- **cli,main**: add project subcommand and refactor session handling ([dae4c3e](https://github.com/urmzd/agentspec/commit/dae4c3e5244a28d5eba452bc3932fe4c625da170))
- **session**: add Copilot and Gemini adapters, refactor session module ([da22692](https://github.com/urmzd/agentspec/commit/da22692b24c32ab2d608daab15d8d23a78512841))

### Features

- **tui**: wire up link/unlink and add delete with live refresh ([3d4964a](https://github.com/urmzd/agentspec/commit/3d4964a96bc5f0296215583bff0effa4c9d263da))
- **prune**: add prune command to remove broken resources and stale entries ([52741f4](https://github.com/urmzd/agentspec/commit/52741f47169dde9175e9e7071d25e21dbf59252b))
- **tui**: add configuration list screen ([cc2f6a2](https://github.com/urmzd/agentspec/commit/cc2f6a2065f58d6c498e0c0582d1a6fba4dcf05f))
- **tools**: recognize new session adapters and aliases ([f8a053d](https://github.com/urmzd/agentspec/commit/f8a053d3ef975c2755646374d9724a0d1838e331))
- **ops**: add project config creation and update for new resource kinds ([bd27fa9](https://github.com/urmzd/agentspec/commit/bd27fa9cc8f39ddbde52ecaf5839a4691b8041e5))
- **ops**: add project sync operations ([f55e384](https://github.com/urmzd/agentspec/commit/f55e384272b751415f1b92179ae05b7054093b88))
- **project_files**: static registry of project file specs ([b6cb3f0](https://github.com/urmzd/agentspec/commit/b6cb3f053dcafec297f186fd654afd42e7c139ca))
- **adapters**: add instruction file adapter for editor-specific rules ([48d476d](https://github.com/urmzd/agentspec/commit/48d476d407ad2d4b036c5606c3b0ac50cfac4d1b))
- **config**: add shared project and memory directories ([465dd3a](https://github.com/urmzd/agentspec/commit/465dd3acd628f9e3850892d9cd4eb5c8cc363b7f))
- **ir,inventory**: expand resource model with instruction files and project tracking ([f0bc485](https://github.com/urmzd/agentspec/commit/f0bc4859857e082e8835204ca43951e8cd2628ba))
- **tui**: add info tab showing configuration and tool detection ([5af18b9](https://github.com/urmzd/agentspec/commit/5af18b93500c686c23da5766d15c197008aa0996))
- **ops**: wire up --path parameter through sync pipeline ([6b42e58](https://github.com/urmzd/agentspec/commit/6b42e580ef70d00a477224a487c3619906a47f66))
- **cli**: add --path parameter to status and sync commands ([4f970f2](https://github.com/urmzd/agentspec/commit/4f970f281f3e15fcbc41da4ad25be034c9543e15))

### Bug Fixes

- **tui**: collapse nested if to satisfy clippy ([cca4cc9](https://github.com/urmzd/agentspec/commit/cca4cc996248cbf96a7ca21631f102131a5c4d97))
- **manage**: support @subpath and #branch suffixes for git sources ([ab8108c](https://github.com/urmzd/agentspec/commit/ab8108c8683383de9de3fe38e70af1649070f161))
- **manage**: support @branch suffix for all git sources ([0acf11b](https://github.com/urmzd/agentspec/commit/0acf11b1e6be75b358d217ac5fc0382d63fb58da))
- **discover**: remove unnecessary reference in contains_key calls ([eefa655](https://github.com/urmzd/agentspec/commit/eefa655300c8f85989816bd69fbe21537169907d))

### Documentation

- update showcase assets and demo interactions ([6ba8aed](https://github.com/urmzd/agentspec/commit/6ba8aed9368804ee2423f83628e182f85cd29385))
- add roadmap and update readme ([47363ba](https://github.com/urmzd/agentspec/commit/47363ba11eca0d6927e03ae1be7797cf782c3f02))
- add configuration section to readme ([e34fdc4](https://github.com/urmzd/agentspec/commit/e34fdc4cb8ce14f61234d64b2f095bfad39e7453))
- refactor resource conventions documentation ([c1542c8](https://github.com/urmzd/agentspec/commit/c1542c82028dfdf4abd4cba8ca6fb3fcc4c55ba2))
- refactor README with improved structure and clarity ([a56b065](https://github.com/urmzd/agentspec/commit/a56b0659cdd2b76aedddb20e8e5b192871ebb281))

### Refactoring

- **tui**: improve code formatting in UI modules ([61536d4](https://github.com/urmzd/agentspec/commit/61536d40541fa98adaa37041cf12746ee32b55bd))
- improve code formatting in core and adapter modules ([47bb131](https://github.com/urmzd/agentspec/commit/47bb131533fbe978f92b40c8ff79f49374fb58c7))
- **ops**: improve code formatting and organization ([5e56a00](https://github.com/urmzd/agentspec/commit/5e56a007cd6eabe00bba4edb67a89ca5ed0e6f0b))
- **ops**: use consolidated frontmatter validation ([a14c27a](https://github.com/urmzd/agentspec/commit/a14c27a8abb10ccdb6427d4e50f89f830353612b))
- **discover**: extract walk entry logic and validation helpers ([270d761](https://github.com/urmzd/agentspec/commit/270d761cb4825a021a533900682b2983d05bcbf3))

### Miscellaneous

- bump version to 0.4.1 ([0ccc7cd](https://github.com/urmzd/agentspec/commit/0ccc7cdc6923a2ec8ee6158461c9276ae64fb7c4))
- remove install.sh script ([80421e4](https://github.com/urmzd/agentspec/commit/80421e4a296a959680dc4fc69ba6e8adb451bc02))
- move install script to scripts directory ([447c456](https://github.com/urmzd/agentspec/commit/447c456ae537786736ad352d3ec1b27c5d4117b5))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.4.1...v0.5.0)


## 0.4.1 (2026-04-05)

### Bug Fixes

- improve session parsing performance and unicode-safe truncation (#6) ([343ea88](https://github.com/urmzd/agentspec/commit/343ea88fd18836e9909d074afc8f9e45d4a95e15))

### Miscellaneous

- add linguist overrides to fix language stats (#7) ([1f49ea1](https://github.com/urmzd/agentspec/commit/1f49ea19e0446e7c20e36052847460dc5523e8de))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.4.0...v0.4.1)


## 0.4.0 (2026-04-05)

### Features

- unify all resource types under tagged entity model ([85797e8](https://github.com/urmzd/agentspec/commit/85797e854619232832e021f09101db8fd9afd2ba))

### Refactoring

- improve code formatting and consistency ([e8fd9ef](https://github.com/urmzd/agentspec/commit/e8fd9efb65a597413961f727a34c7a26e747cfca))
- remove legacy lockfile consumers and dead code ([a40cab8](https://github.com/urmzd/agentspec/commit/a40cab86e495ce051c5895a485d98827a49d17cd))

### Miscellaneous

- merge remove-dead-code branch into unified entity model ([6a14e7c](https://github.com/urmzd/agentspec/commit/6a14e7cacf8c49816333bf5b3d2b244155330569))
- **github**: update verification command in CI workflow ([72a832b](https://github.com/urmzd/agentspec/commit/72a832b1e95fd01e711c6a7b9d462f8dfce1080e))
- **hooks**: add git commit message hook infrastructure ([4e03756](https://github.com/urmzd/agentspec/commit/4e03756cbf78f538ae5d60265621a1803463cba2))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.3.0...v0.4.0)


## 0.3.0 (2026-04-05)

### Features

- **settings**: add tool settings abstraction ([2e13ed3](https://github.com/urmzd/agentspec/commit/2e13ed382d3906463144f03167fc3eebb8a5e406))
- **session**: add universal session discovery ([46e7146](https://github.com/urmzd/agentspec/commit/46e71461366fb973032fa1f409778e69ab74d701))
- **session**: implement Claude and Codex session adapters ([ae7d4d2](https://github.com/urmzd/agentspec/commit/ae7d4d2ef4b16904e8ddb5fc8cc6bfbd4c21f663))
- **session**: define session IR and adapter trait ([6abea49](https://github.com/urmzd/agentspec/commit/6abea490d51853f0328593ab501b393b38a919fe))

### Bug Fixes

- resolve clippy and fmt CI failures ([64ca63b](https://github.com/urmzd/agentspec/commit/64ca63be8459203464947d0d370db3b8af393000))
- make install.sh executable ([22f92a6](https://github.com/urmzd/agentspec/commit/22f92a64b4adeb26dda08e72673b55689814d54b))

### Documentation

- add architecture plan and standards reference ([f0794a8](https://github.com/urmzd/agentspec/commit/f0794a84e4ee3cb49d41504d16b4f3f86466092d))

### Miscellaneous

- remove dead code and incorrect allow(dead_code) annotations ([55272fd](https://github.com/urmzd/agentspec/commit/55272fd876c6bd70b80723218edc0330f54411e2))
- configure git commit message hook ([46cf65e](https://github.com/urmzd/agentspec/commit/46cf65e3da6a739e6faf246463e4066920079893))
- bump version to 0.2.0 ([b098b0d](https://github.com/urmzd/agentspec/commit/b098b0d5baec616b5c64d2d91e8aaa7b2792feec))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.2.0...v0.3.0)


## 0.2.0 (2026-04-04)

### Features

- add inventory management with discover, manage, verify, dedup, and memory commands ([f4295f1](https://github.com/urmzd/agentspec/commit/f4295f128e8a8054d7274202109295b6f1c6bb1e))
- add session management and update README ([d9c49ec](https://github.com/urmzd/agentspec/commit/d9c49ec48b0d41a0cda54dc3b9ea85eb237758da))

### Documentation

- remove legacy lock file reference from README ([a100070](https://github.com/urmzd/agentspec/commit/a100070e40c4da1c70aea25ab560646e03a59608))

[Full Changelog](https://github.com/urmzd/agentspec/compare/v0.1.0...v0.2.0)


## 0.1.0 (2026-04-04)

### Features

- initial release of agentctl ([2b30183](https://github.com/urmzd/agentspec/commit/2b30183d8649838b604408b9c28926037a3ef07d))

### Bug Fixes

- switch reqwest to rustls-tls for musl builds ([f5e799d](https://github.com/urmzd/agentspec/commit/f5e799d3134c349604714a8081480c07d2012b64))

### Refactoring

- rename to agentspec ([006a27a](https://github.com/urmzd/agentspec/commit/006a27a2fe023f9754088b7ade3d0539a3777e8f))

### Miscellaneous

- fix rustfmt formatting ([125ec42](https://github.com/urmzd/agentspec/commit/125ec4252190bc0a06b8f8455405ff937f9a2d66))
