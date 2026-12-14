# NOTICE — provenance, modifications and credits

`larp-gtx10xx` is a community-maintained source repository for running a title on
legacy GPUs (NVIDIA Pascal / GTX 10xx first) through the LARP/LarpCity compatibility
layer. **It contains no game files, code or assets.** You need your own copy of the
title. It is not affiliated with or endorsed by the title's developer or publisher.

## Provenance

1. **LarpCity (`larp`)** — https://github.com/larpcity/larp — GPL-3.0-or-later.
   The program, its documentation and the credits in `README.md` come from there.
2. **Donor baseline** — `cgz12345/larp-nomesh-patch` (GPL-3.0-or-later), now continued
   as [`cgz12345/vodka-legacy`](https://github.com/cgz12345/vodka-legacy).
   The root commit of this repository is a snapshot of that donor tree at donor HEAD
   `2057ccbf869c18c9e40eda91de1110f74e9ea61d` (compute-based mesh-shader emulation,
   no-barycentrics / non-RT paths for Volta, Pascal, RDNA 1 and older GPUs).
   The copyright and provenance headers in `crates/larp-gpu/src/mesh_emu.rs` are kept.
3. **This fork's changes** — the commits after the root commit, listed in
   [`docs/fork.md`](docs/fork.md) and `git log`. They are released under the same
   licence, GPL-3.0-or-later.

This repository is derived from the LarpCity/LARP lineage (itself a modified version of
[VIctory](https://github.com/Marvisak/VIctory)). The full upstream credits are in
`README.md` § *Credits, Contributors & License*. With thanks to the LarpCity maintainers,
cgz12345 and every tester who reported hardware results.

## Licence

GPL-3.0-or-later. See [`LICENSE`](LICENSE). Any redistribution of this tree or of a
binary built from it must keep this notice, the licence and the attribution above.
