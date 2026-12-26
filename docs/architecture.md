# HTTP architecture

Application -> HTTP client/server semantic API -> request/response model -> transport trait -> protocol adapter -> socket/TLS provider.

Core owns HTTP semantics. Adapters own DNS, TLS, proxies, pooling and protocol engines. Security requirements: bounded resources, TLS verification by default, origin-aware redirects, redacted credentials and strict framing validation.
