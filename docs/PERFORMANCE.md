# Initial native performance observations

Measured on the development Mac on 2026-10-12 using the debug Tauri build, at a captured fullscreen size of 3440×1440. Both configurations used six maximum subflips and a 1,200 ms wave. These are short diagnostic samples, not a controlled benchmark or a sustained TV test.

Process CPU counters included the native app and the WebKit GPU, networking, board, and temporary controls processes belonging to that launch. Other applications' WebKit processes were excluded. A CPU percentage of 100% means one fully occupied core, not the whole machine. The “GPU” process's CPU counter does not measure GPU utilization.

| Observation | Result |
| --- | --- |
| Settled 8×56 board, 20.45 seconds | About 0.01 CPU-seconds total: roughly 0.05% of one core, near the counter's resolution. |
| 8×56 ordinary/test/control exercise, 33.90 seconds | 3.93 CPU-seconds total; 11.6% mean; highest sampled aggregate 121.7%. |
| 6×22 ordinary/test/control exercise, 33.88 seconds | 3.10 CPU-seconds total; 9.2% mean; highest sampled aggregate 107.9%. |
| 6×22 process breakdown during that exercise | Native host 0.42 CPU-seconds; WebKit GPU process 2.00; board web content 0.52; controls 0.15; networking 0.01. |

The two interaction runs used different content/pages and included control-window operations. Do not interpret their difference as a measured percentage speedup. The useful finding is that rendering creates brief bursts, while the settled board has no continuous animation loop. The 250 ms Rust tick emits a snapshot only when playback changes.

Summed RSS after the respective interaction samples was about 653 MiB for 8×56 and 400 MiB for 6×22, excluding the closed controls window. RSS is not unique physical footprint and can double-count shared pages; this only flags webview/rendering memory as an area to measure properly before selecting deployment hardware.

A later one-second macOS stack sample reported a 42.9 MB physical footprint for the native host alone (43.6 MB peak). Its main thread spent most samples waiting for events, with occasional WebKit layer updates. This excludes the separate webview processes. The final weather page was visually verified; a subsequent controls recheck encountered screen-capture errors, without evidence of a native event-loop deadlock in that sample.

The local configuration explicitly chooses 6×22: 132 cells instead of 448. The product has no implicit dimensions. Window fitting changes the cells' physical size without adding cells. Backend pagination handles the smaller grid; aircraft/test interruptions stay on one page.

No speculative animation rewrite was made. The existing `maxFlips` setting is the first tuning knob for later work. Next measurements should use a release build, fixed content and transition counts, the intended TV resolution, native allocation/graphics tools, and a sustained run. Check visual quality and transition acknowledgments along with CPU and memory.
