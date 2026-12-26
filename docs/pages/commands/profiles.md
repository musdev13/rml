# profiles

Saved game accounts. They are made by [`rml login ms`](login/ms.md) and [`rml login ely`](login/ely.md) with `--save`.

```sh
rml profiles list
rml profiles list --provider ely
rml profiles show Musek
rml profiles delete Musek
```

| Command | Description |
| --- | --- |
| `rml profiles list` | The saved names of `--provider`; with `--offline` the stored offline names |
| `rml profiles show <NAME>` | What is known about the account, without its tokens |
| `rml profiles delete <NAME>` | Delete the profile. If it was the default account, there is none afterwards |
| `rml profiles default` | Show the [default account](run.md#default-account-and-offline-names) |
| `rml profiles set-default <NAME>` | Use this saved profile for launches that name no account |
| `rml profiles set-default --offline <NAME>` | The same with an offline name, which is stored too |
| `rml profiles clear-default` | Have no default account |
| `rml profiles add-offline <NAME>` | Store an offline name |
| `rml profiles remove-offline <NAME>` | Forget it |

| Option | Description |
| --- | --- |
| `--provider <PROVIDER>` | `ms` (default) or `ely` |
| `--auth-path <DIR>` | Directory with the saved profiles. Defaults to `auth_path` from config |
| `-j, --json` | Print results as JSON |
