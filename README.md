## Awful thing that should never be used in production.

Macros used to convert debug value of serde_json::Value to a strict type.
May be error prone, should be checked manually.
Does not detect HashMap.