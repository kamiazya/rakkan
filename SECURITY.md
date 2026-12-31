# Security policy

## Reporting a vulnerability

Please report vulnerabilities privately through GitHub's private vulnerability reporting: open the **Security** tab of this repository and choose **Report a vulnerability**. Do not open a public issue for a security problem.

Please include what is affected, how to reproduce it, and what impact you expect. We will acknowledge the report and keep you informed while it is investigated.

## Scope

rakkan is a research preview. There are no releases or supported versions yet; reports are handled against the latest commit on `main`.

In scope: the embedding and detection code, the specification, the CI configuration and the repository settings. A way to remove or forge a mark, or to move one to another image without the key, is a known limit of the method, described in [what a mark can and cannot show](docs/explanation/what-a-mark-shows.md); please report it if it breaks a guarantee that the README or the specification states, for example a false detection rate far above the stated estimate, or a misread that returns a different ID within the stated correction radius.
