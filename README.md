implements the [garrysmod-xinput](https://github.com/mitterdoo/garrysmod-xinput/) module for linux using [gilrs](https://crates.io/crates/gilrs)

## implementation differences

this is notably Not XInput, but instead implementing xinput lua interface `garrysmod-xinput` exposes using a *different* input library. this is bound to cause issues, but ideally should be mostly similar

currently the time parameter to the hooks is always 0. blame time being hard to work with