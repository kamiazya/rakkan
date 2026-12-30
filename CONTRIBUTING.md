# Contributing

rakkan is a research preview maintained by one author. For now:

- **Issues are welcome**: bug reports, questions, measurements that disagree with ours, and suggestions for the format, the detector or the documents.
- **Code pull requests are not accepted.** This includes changes to the specification, the test vectors and the evaluation data. If you have a fix, describe it in an issue; it may be reimplemented by the maintainer.
- **Security problems** are reported privately, as described in [SECURITY.md](SECURITY.md), not in a public issue.

## Why pull requests are closed for now

The project is licensed under AGPL-3.0-only, and parts of it may be relicensed under more permissive terms later. Relicensing needs the agreement of every copyright holder of the affected files. A contribution under the AGPL, or with a Developer Certificate of Origin sign-off, does not by itself give that right. Until the project decides how contributions are licensed (for example with a contributor agreement), it does not take code from others.

## Third-party material

Anything not written for this project, such as images, data, test vectors or code, enters it only with its source and its license recorded next to it, and only under terms that allow it to be distributed with the project. Material whose rights are unclear is left out until they are clarified.

The directory [`test-vectors/`](test-vectors/README.md) is stricter, because everything in it is released under CC0-1.0: only inputs and expected values made for this project go there, never third-party material. A new file is listed in [REUSE.toml](REUSE.toml), and the README of the directory says how it was made.
