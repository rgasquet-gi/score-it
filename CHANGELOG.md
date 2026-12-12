# Changelog

## [0.1.2](https://github.com/rgasquet-gi/score-it/compare/v0.1.1...v0.1.2) (2026-12-12)


### Jeux

* add Belote ([4a4fe30](https://github.com/rgasquet-gi/score-it/commit/4a4fe30f98e79ab4d4a5c73b7bbb3dd9c7bcd781))
* add Celestia ([791eaf7](https://github.com/rgasquet-gi/score-it/commit/791eaf70b9b02bf34bcd2299762e8c9f45762d16))
* add Cerbère ([cb891e0](https://github.com/rgasquet-gi/score-it/commit/cb891e097b0417393d425bf1a9e3c7dc494095db))
* add Emblèmes ([cdd9a8c](https://github.com/rgasquet-gi/score-it/commit/cdd9a8c3806eb55c856c3fc7f9b21e46a1575505))
* add Flip 7 ([efe2b55](https://github.com/rgasquet-gi/score-it/commit/efe2b551829547c9108ab45d132fbed993a7e0d5))
* add Kronologic ([8b8116e](https://github.com/rgasquet-gi/score-it/commit/8b8116e91ac068af0bb0275a0452dbdce0057e5f))
* add Le Roi des Nains ([b6aef89](https://github.com/rgasquet-gi/score-it/commit/b6aef89f49fab4dd9ebffb36357d19bf548705ac))
* add Occupation ([7fadc83](https://github.com/rgasquet-gi/score-it/commit/7fadc834f36042f52e4e04abfda2c38ed84b6295))
* add Odin ([d3fc6f9](https://github.com/rgasquet-gi/score-it/commit/d3fc6f9df46ecfff095be4d9c6819183a6b119fb))
* add Petite Mer ([4dc92a3](https://github.com/rgasquet-gi/score-it/commit/4dc92a302020c4637c7f1e7b06156a0b653cd1c1))
* add Présages ([8c8d204](https://github.com/rgasquet-gi/score-it/commit/8c8d20456e13a530cef44dddd327fabd03b4c247))
* add Traîtres à bord ! ([89715f3](https://github.com/rgasquet-gi/score-it/commit/89715f3280a93df0bb707c4778c5977ffd7bc0bd))
* add Usual Crapules ([99a0ee8](https://github.com/rgasquet-gi/score-it/commit/99a0ee83226e41f86211f9ac366f5c2b654f2042))


### Corrections

* **release:** keep Cargo.lock in step with the version ([e93e41b](https://github.com/rgasquet-gi/score-it/commit/e93e41b8c62ede0a807ab46fe59936a2948d4a15))


### Documentation

* list the 38 games ([448a14c](https://github.com/rgasquet-gi/score-it/commit/448a14c6366a40a3bad167e32d2a2740b48299aa))

## [0.1.1](https://github.com/rgasquet-gi/score-it/compare/v0.1.0...v0.1.1) (2026-12-12)


### Corrections

* **container:** build wasm-bindgen from source on arm64 ([d2791fa](https://github.com/rgasquet-gi/score-it/commit/d2791fa5d7f2a8fcc503ccf6ac35875387ca62a6))

## 0.1.0 (2026-12-12)


### Nouveautés

* **api:** add catalog search, collections and recommendations ([c062593](https://github.com/rgasquet-gi/score-it/commit/c0625937dce142a275f279d7d62add234d34430a))
* **api:** add friends, leaderboards, statistics and the yearly recap ([66e4de6](https://github.com/rgasquet-gi/score-it/commit/66e4de61335e0fa8205e4966d2d8ad475a1a32eb))
* **api:** add sign-up, sign-in, profile, password reset and RGPD export and deletion ([556cfa9](https://github.com/rgasquet-gi/score-it/commit/556cfa9f8a4de1eff673e7000ff923d579e0b8c2))
* **api:** add the admin dashboard statistics ([d5edef0](https://github.com/rgasquet-gi/score-it/commit/d5edef053226f48f327eaca7a041402cccc2377f))
* **api:** award badges ([b3678fa](https://github.com/rgasquet-gi/score-it/commit/b3678fabbe79f19601ec997ea52be8f89a891c4e))
* **api:** expose instance information and record only submitted searches ([0edc2bd](https://github.com/rgasquet-gi/score-it/commit/0edc2bdf3b5f7359fc419c57c70ec5260eed8f38))
* **api:** start, count and finish games with ELO updates ([55655fa](https://github.com/rgasquet-gi/score-it/commit/55655fa93b5e1fe94704df4fb6cce0caea7f6e13))
* **app:** add the application shell ([8fe8d9a](https://github.com/rgasquet-gi/score-it/commit/8fe8d9a111ec4ca9c1518372601879fc335f6f07))
* **app:** add the data types shared by the server and the browser ([eb47b4d](https://github.com/rgasquet-gi/score-it/commit/eb47b4d6bb0421dce354cb64358b27369c7708dd))
* **app:** send a nonce-based Content-Security-Policy with every page ([233a2fa](https://github.com/rgasquet-gi/score-it/commit/233a2fafe09478ff025b7691f30b84e128bb4623))
* **auth:** add Argon2 passwords, cookie sessions and sign-in rate limiting ([788d759](https://github.com/rgasquet-gi/score-it/commit/788d7591d726ed9fd7dd79e8e8f339b8facedae6))
* **auth:** record the last visit of each user ([266af12](https://github.com/rgasquet-gi/score-it/commit/266af1242c2dfdd17b5dfcba89289becd3086de2))
* **auth:** require accepting the terms and the age declaration at sign-up ([114a375](https://github.com/rgasquet-gi/score-it/commit/114a375d0dd03ba02d78841dd36798b0815bf4dd))
* **auth:** send password reset links by SMTP ([b473407](https://github.com/rgasquet-gi/score-it/commit/b4734073cd83f261a3390842726dfcf20121af03))
* **core:** add a sandboxed expression language for scoring formulas ([69f549a](https://github.com/rgasquet-gi/score-it/commit/69f549a484906cfe4dc6aea6503e03f841c6dc2b))
* **core:** add multiplayer ELO ratings ([31b94e9](https://github.com/rgasquet-gi/score-it/commit/31b94e9d2b9dc41092fe5849051b3bc8f833d11a))
* **core:** add win conditions and per-round sanity checks ([9d33ca7](https://github.com/rgasquet-gi/score-it/commit/9d33ca7062bbfec62763fa497f3bd04fe0b37c5c))
* **core:** compute round scores, totals, ranks and winners ([af6daa1](https://github.com/rgasquet-gi/score-it/commit/af6daa19449c425f0b0c7e0d4ec98e3ca2ea1cfb))
* **core:** define and validate the YAML game format ([e02ee77](https://github.com/rgasquet-gi/score-it/commit/e02ee776242754bb0a11aebea7f67e62ba2cf4d6))
* **core:** load the game catalog from a directory, with accent-insensitive search ([713be9a](https://github.com/rgasquet-gi/score-it/commit/713be9a7d50947aca1677623bb2d53debecca2a3))
* **db:** add the PostgreSQL schema ([265030c](https://github.com/rgasquet-gi/score-it/commit/265030cdaba575c5435934630c69c47c4fc3140c))
* **db:** record terms acceptance and last activity of users ([e8fa401](https://github.com/rgasquet-gi/score-it/commit/e8fa4014c3f04cb1ee0f577e3edff252cd5faaf6))
* **deploy:** add a Podman kube play manifest ([210ee68](https://github.com/rgasquet-gi/score-it/commit/210ee68dab113be01a70e9e4187deef1888bd317))
* **deploy:** add Podman Quadlet units ([521ffe8](https://github.com/rgasquet-gi/score-it/commit/521ffe88b26d01ea9de8ac28c72aaeaa6e380147))
* **deploy:** legal settings in the Helm chart, Quadlet and Podman ([94fc246](https://github.com/rgasquet-gi/score-it/commit/94fc246343fe5406d83d4507b987c6e04f910b2e))
* **helm:** add service account, autoscaling, disruption budget and helm test ([5496bb8](https://github.com/rgasquet-gi/score-it/commit/5496bb8ac94fa17c7cbea84fbdb938daee825c25))
* **helm:** add the chart skeleton and values ([795bf95](https://github.com/rgasquet-gi/score-it/commit/795bf95e068ef8f4e72f31050d53ce63bfea0522))
* **helm:** bundle a PostgreSQL StatefulSet that keeps its password on upgrade ([39bb3df](https://github.com/rgasquet-gi/score-it/commit/39bb3dfe62cc159ccb7c2f27157a9260c17d2f28))
* **helm:** deploy the application with restricted security contexts ([b98bdd4](https://github.com/rgasquet-gi/score-it/commit/b98bdd40a5ae60b0d0b865b3336d003f503d4811))
* **helm:** expose with an Ingress or an OpenShift Route ([f6e6305](https://github.com/rgasquet-gi/score-it/commit/f6e63056e6be014da1e62c5ec6352ecb67f564d0))
* **helm:** restrict traffic with NetworkPolicies ([b77edb9](https://github.com/rgasquet-gi/score-it/commit/b77edb965f24d495e2776b319f1fe06ea4d37635))
* **legal:** legal notice, privacy policy and terms pages from configuration ([da2a65a](https://github.com/rgasquet-gi/score-it/commit/da2a65a9025177d6eb483351b96a836b01f2f441))
* **server:** add a healthcheck subcommand for minimal container images ([d323319](https://github.com/rgasquet-gi/score-it/commit/d323319c0eedb5c4a8ef664acff0b3fd83c8d638))
* **server:** add security headers, a CSRF origin check and request limits ([ef54f36](https://github.com/rgasquet-gi/score-it/commit/ef54f3650d5960f654c47426507eab9130483ba1))
* **server:** build DATABASE_URL from DB_* variables and check remote URLs ([9e9b2f1](https://github.com/rgasquet-gi/score-it/commit/9e9b2f119e09b420c550e05c87b8b139c4ea26f8))
* **server:** load games from several directories ([2fba033](https://github.com/rgasquet-gi/score-it/commit/2fba033ee49088d8e2f61238c96cabb3e5b49b9a))
* **server:** serve the app with migrations, health checks and catalog hot reload ([675e5ad](https://github.com/rgasquet-gi/score-it/commit/675e5ad999b40d2cd0614c3602745fe9301b4bbb))
* **ui:** add leaderboards, friends and game history ([188f6ee](https://github.com/rgasquet-gi/score-it/commit/188f6ee50fd9b17f025b923bd7b8ae85852499ae))
* **ui:** add sign-in, sign-up and password reset screens ([06dc2da](https://github.com/rgasquet-gi/score-it/commit/06dc2da7a5713384cda0f98ec850c7bab94b25ee))
* **ui:** add the app shell, router, navigation and shared components ([a3f578d](https://github.com/rgasquet-gi/score-it/commit/a3f578d6ead03d93ed98c097c07cbfea95be521b))
* **ui:** add the home screen and the game catalog ([5022fc6](https://github.com/rgasquet-gi/score-it/commit/5022fc66e4fdda5885b7309e8eadab06a58955ac))
* **ui:** add the mobile-first stylesheet from the Score It brand guide ([c33c3e8](https://github.com/rgasquet-gi/score-it/commit/c33c3e881ba7b97b15a5a50837e0065d7a6c2c43))
* **ui:** add the profile, yearly recap and admin dashboard ([5d7b17c](https://github.com/rgasquet-gi/score-it/commit/5d7b17cad4f5a22076e92ff2a83e965bfe87ed2c))
* **ui:** choose players, friends, guests and teams before a game ([0f9e913](https://github.com/rgasquet-gi/score-it/commit/0f9e913e3eb356bdffd21c1eacf63493110ea6f2))
* **ui:** count a game with live totals, corrections and results ([bd192b6](https://github.com/rgasquet-gi/score-it/commit/bd192b634ddf2562255df438e088dadd51ecc365))
* **ui:** make the app installable on the home screen ([426e4a3](https://github.com/rgasquet-gi/score-it/commit/426e4a3614607351cac1cd1833a462056ea8d715))
* **ui:** put single-step number fields on one line ([7c2fda6](https://github.com/rgasquet-gi/score-it/commit/7c2fda62153c4b236560368d85ad87ab64ee6678))


### Jeux

* **6-qui-prend:** add 6 qui prend !, ends at 66 bull heads ([9938195](https://github.com/rgasquet-gi/score-it/commit/99381957d9d28ea49a4e31a4f297ddcf828a5307))
* **7-wonders:** add 7 Wonders, with automatic science points ([d49e100](https://github.com/rgasquet-gi/score-it/commit/d49e1009883a4136feeaf9654b93b1140f06b338))
* **aventuriers-du-rail:** add Les Aventuriers du Rail ([6b2d2b5](https://github.com/rgasquet-gi/score-it/commit/6b2d2b56e78af949288445dc83df71f311fac916))
* **bang:** add Bang!, roles and winning side ([1715edc](https://github.com/rgasquet-gi/score-it/commit/1715edc5d43e46370c495839844d8777c48caf11))
* **carcassonne:** add Carcassonne, scored decompte by decompte ([6228515](https://github.com/rgasquet-gi/score-it/commit/622851552be52bce5f8c4d89cbfee84e5183c85e))
* **citadelles:** add Citadelles, colour and completion bonuses ([135fc2e](https://github.com/rgasquet-gi/score-it/commit/135fc2e260a53abf4e3d326f1fa526a8fcb3afb7))
* **codenames:** add Codenames, red and blue teams ([ebb7208](https://github.com/rgasquet-gi/score-it/commit/ebb7208b869aa8253a2e37041afd0c33dc7adcc7))
* **courtisans:** add Courtisans ([e119fad](https://github.com/rgasquet-gi/score-it/commit/e119fada740681c1530033ca0f0010a049426fd2))
* **dune-imperium:** add Dune Imperium, spice breaks ties ([ad9e3f9](https://github.com/rgasquet-gi/score-it/commit/ad9e3f935c44192b37cac5c392689ec3dd04d5be))
* **exploding-kittens:** add Exploding Kittens ([691329c](https://github.com/rgasquet-gi/score-it/commit/691329c71f29504223693632e5cf4da991af8bda))
* **fiesta-de-los-muertos:** add Fiesta de los Muertos, cooperative ([834eb68](https://github.com/rgasquet-gi/score-it/commit/834eb68fe8a442a4810afb4082ba57ca95a2aa39))
* **galerapagos:** add Galèrapagos, only survivors win ([9461872](https://github.com/rgasquet-gi/score-it/commit/9461872da18249fd597f7338261eca8019b65ed2))
* **les-cinq-rois:** add Les Cinq Rois, eleven rounds ([0eb5d33](https://github.com/rgasquet-gi/score-it/commit/0eb5d33d81db59128b83f37f229dc2281eacd5dc))
* **love-letter:** add Love Letter, favour tokens by player count ([367b5ee](https://github.com/rgasquet-gi/score-it/commit/367b5ee52ebc97804716123785e4367e947d1226))
* **oriflamme:** add Oriflamme ([949d3d7](https://github.com/rgasquet-gi/score-it/commit/949d3d7112c1d11687f815c977ece8a9b56d2910))
* **papayoo:** add Papayoo, with the 250-point round check ([ab79c14](https://github.com/rgasquet-gi/score-it/commit/ab79c14255da04142af21623500eb32423012442))
* **rami:** add Rami penalty scoring ([62cc9d4](https://github.com/rgasquet-gi/score-it/commit/62cc9d427ae5eaa6d253b6f0108978c9fe7ab77a))
* **saboteur:** add Saboteur, gold over three rounds ([5349607](https://github.com/rgasquet-gi/score-it/commit/5349607e5248ff3555d202d43bc8204b41bb2436))
* **skull-king:** add Skull King, bids, bonuses and trick count check ([db51f51](https://github.com/rgasquet-gi/score-it/commit/db51f516e9cd2025fe805a497879b28e7214e3db))
* **skyjo:** add Skyjo, with the doubled score of the closing player ([2aa3bd8](https://github.com/rgasquet-gi/score-it/commit/2aa3bd8dbd3f20320ca67770421a3d1260ef0ae7))
* **tarot:** add Tarot, contracts, bouts, petit au bout and poignées ([75c9ffc](https://github.com/rgasquet-gi/score-it/commit/75c9ffcbee2a397bc7be16f065d17dbfea6697ca))
* **terraforming-mars:** add Terraforming Mars final scoring ([05b4829](https://github.com/rgasquet-gi/score-it/commit/05b48294ad9523d2b1415182f593ce3b5d0b7168))
* **the-crew:** add The Crew, a cooperative mission log ([11366b7](https://github.com/rgasquet-gi/score-it/commit/11366b7274199e987b2b6083d6b84d5a80271789))
* **timebomb:** add Time Bomb, Sherlock and Moriarty teams ([31fcea8](https://github.com/rgasquet-gi/score-it/commit/31fcea8b3b538d9b57a0adabe1af3b9414696304))
* **trio:** add Trio ([c140f88](https://github.com/rgasquet-gi/score-it/commit/c140f8825b985f671ddc48b033dd861f4bbad57b))


### Corrections

* **account:** keep shared games when an account is deleted ([d836e8f](https://github.com/rgasquet-gi/score-it/commit/d836e8f0494d0fff124bac7b186864e58a45182b))
* **api:** send rounds and seats as JSON ([d3ba35f](https://github.com/rgasquet-gi/score-it/commit/d3ba35f9a0ad94f5beeffa1d0f4fe4b53f5d5458))
* **auth:** rate-limit registrations per client ([8e60574](https://github.com/rgasquet-gi/score-it/commit/8e6057448aecd2cf554d600971b18091349be5e9))
* **auth:** run Argon2 off the async runtime ([84f6aff](https://github.com/rgasquet-gi/score-it/commit/84f6aff3134537d2634e14dc492332312d010292))
* **core:** bound the length and nesting of formulas ([346d0a4](https://github.com/rgasquet-gi/score-it/commit/346d0a4a3334407c7a991481c0c8f0f88452e4c1))
* **core:** refuse game files larger than 256 KiB ([30cae7d](https://github.com/rgasquet-gi/score-it/commit/30cae7df2740dc1a6d82c4cace70e94c1113d9a0))
* **deps:** adapt to rand 0.10 and sqlx 0.9 ([e952159](https://github.com/rgasquet-gi/score-it/commit/e9521594b584b37f4db3f06dac25a34ba98fbcc3))
* **games:** quote the Love Letter label so every YAML parser accepts it ([01f780c](https://github.com/rgasquet-gi/score-it/commit/01f780c2628212ec3c0f5b75557d5edd276dc22b))
* **ui:** render the version line identically on server and browser ([3402f51](https://github.com/rgasquet-gi/score-it/commit/3402f5132cb9dcd897e2631b71f49b300b1c2eb9))


### Documentation

* add the README ([529a724](https://github.com/rgasquet-gi/score-it/commit/529a724990bbe1effdf9edeec1904599c1e173a5))
* add the security policy ([8a00bab](https://github.com/rgasquet-gi/score-it/commit/8a00bab9045c2979139e2311687cccf7483797b6))
* **deploy:** document Podman, Quadlet, Helm, configuration and operations ([e75d802](https://github.com/rgasquet-gi/score-it/commit/e75d802f65b30b4c15a6b2a3c6e67bfd15fefef2))
* describe security measures and licences ([986ee95](https://github.com/rgasquet-gi/score-it/commit/986ee9559947c628b25d6d459baefd43f83e032f))
* describe the branch, commit and pull request workflow ([57e6dee](https://github.com/rgasquet-gi/score-it/commit/57e6deeed835dcb0bceb32941a8f6d7a542c74de))
* describe the hardening and the v1 penetration test ([6389352](https://github.com/rgasquet-gi/score-it/commit/6389352d02448afdcbf54f17f397a77243d8d8a4))
* **dev:** document the architecture, setup, contributing and releases ([76468d8](https://github.com/rgasquet-gi/score-it/commit/76468d8e1b515a54918cd6480e0e14348b8cca8a))
* **games:** document the game file format ([97202fe](https://github.com/rgasquet-gi/score-it/commit/97202fe4a638d43df43426792a28dde85a605821))
* **games:** list the catalog and explain how to add a game ([32f47d5](https://github.com/rgasquet-gi/score-it/commit/32f47d5ed4cef488aa9dbedca3e5c03bb32c00dc))
* **games:** report the game-by-game counting review ([b3821ea](https://github.com/rgasquet-gi/score-it/commit/b3821ea178a6d836a677d5ea0947a5dd83cb91da))
* GDPR compliance and legal notice for operators ([336a2a3](https://github.com/rgasquet-gi/score-it/commit/336a2a3b0e39970a4b7cc769a22287ba4976302e))
* **guide:** write the player guide ([473f410](https://github.com/rgasquet-gi/score-it/commit/473f410d0725313ecc7bb26f21458329c81175c5))
* **helm:** document the chart for Kubernetes, K3s, RKE2 and OpenShift ([ec9f22f](https://github.com/rgasquet-gi/score-it/commit/ec9f22fcea209a55e046901afd810b65da79e58f))
* **helm:** show that ingressNamespaceSelector is a label selector ([fd1a677](https://github.com/rgasquet-gi/score-it/commit/fd1a67749a54ab227fef2f692cbcf4475277cf80))
* set up the mdBook site with the Score It colours ([a94bf7b](https://github.com/rgasquet-gi/score-it/commit/a94bf7bac04abc59343368c4ed3e80bad8e7762b))
