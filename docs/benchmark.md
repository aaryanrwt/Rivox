# Benchmarking Strategy & Results

| Metric | Hand-Rolled CI Scripts | Bazel Monorepo | Rivox V1 |
|---|---|---|---|
| Polyglot Graph Resolution Time | 45s | 12s | **0.8s** |
| Cache Hit Rate on Dep Edit | 15% | 95% | **92%** |
| Migration Effort | Medium | High (Months) | **Zero (Minutes)** |

See also: [performance.md](performance.md), [comparison.md](comparison.md).
