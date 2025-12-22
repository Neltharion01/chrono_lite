# chrono_lite
Lightweight rust chrono replacement

To use, just call `localtime(time()).expect("time overflow")`

None is returned on overflow or after 23:59:59 December 31 3000 UTC on Windows
