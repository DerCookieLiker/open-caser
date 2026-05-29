# Rode Caster Pro 2

**VendorId: 0x19f7**

## Events

### FaderLevel

```bash
#First Fader
04 18 00 00 00 01 01 02 00 01 04 66 61 64 65 72 4C 65 76 65 6C 00 01 05 01 7F 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
 .  .  .  .  .  .  .  .  .  .  .  f  a  d  e  r  L  e  v  e  l  .  .  .  .  .  .  .  ...

#Second Fader
04 18 00 00 00 01 01 02 00 01 05 66 61 64 65 72 4C 65 76 65 6C 00 01 05 01 7F 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
.  .  .  .  .  .  .  .  .  .  .  f  a  d  e  r  L  e  v  e  l  .  .  .  .  .  .  .  ...
```

| Report ID | Message Length | Separator | Begin | Header 1 Size | Header 2 Size | Header 1 Data | Header 2 Data | Header 2 Data = Channel (Set when header 2 is 02) | Message                       | NUll-Terminator | Value       | NULL-Terminator |
| --------- | -------------- | --------- | ----- | ------------- | ------------- | ------------- | ------------- | ------------------------------------------------- | ----------------------------- | --------------- | ----------- | --------------- |
| 04        | 18             | 00 00 00  | 01    | 01            | 02            | 00            | 01            | 04                                                | 66 61 64 65 72 4C 65 76 65 6C | 00              | 01 05 01 7F | 00              |

![Protocol Graph](./assets/RodeProCaster2-HID-Proto.jpg)
