# Security

## Report a problem

Please do not open a public issue. Use **Security > Report a vulnerability** on the
[GitHub repository](https://github.com/YuraAmirov/ReWin/security).

These are the most serious kinds of problem:

- a change that runs without a new confirmation
- catalog, profile or winget text that ends up running as a command
- a way to make ReWin start a program other than the real `winget`

## What ReWin relies on

ReWin trusts Windows, `winget` and the winget community source. `winget` checks each installer against
the hash in its manifest. ReWin does not inspect the installers or the apps themselves.