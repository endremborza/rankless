"""Public hostnames of the site and its backends, and the alpha's login.

Stdlib + `mcp_server` only, so the stress driver and the monitors read them without
`deploy`'s cloud dependencies. The domain and the API hosts
come from `mcp_server` (`MAIN_DOMAIN`, `BACKENDS`).
"""

import os
from urllib.parse import urlsplit

from mcp_server import BACKENDS, MAIN_DOMAIN

ALPHA_DOMAIN = f"alpha.{MAIN_DOMAIN}"
LIVE_DOMAIN = f"www.{MAIN_DOMAIN}"
ALPHA_BACKEND = urlsplit(BACKENDS["alpha"]).netloc
LIVE_BACKEND = urlsplit(BACKENDS["live"]).netloc
# The alpha is private: its frontend host asks for this variable's `user:password`.
ALPHA_AUTH_VAR = "ALPHA_BASIC_AUTH"
# The header and value that on a signed-in alpha request lift the box-wide limits too
# (`deploy.render_nginx_conf`).
LOADTEST_HEADER = ("X-Loadtest", "1")


def alpha_login() -> tuple[str, str]:
    user, _, password = os.environ[ALPHA_AUTH_VAR].partition(":")
    return user, password
