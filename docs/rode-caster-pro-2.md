# Rode Caster Pro 2

**VendorId: 0x19f7**

## Protocol Breakdown

### Start Frame

| Offset   | Size | Field          | Description                                     |
| -------- | ---- | -------------- | ----------------------------------------------- |
| 0        | 1    | Report-ID      | IN: `0x04` OUT: `0x03`                          |
| 1-4      | 4    | Message Length | u32 LE                                          |
| 5        | 1    | Event Type?    | seen: `0x01`(events) \|`0x02` (status report)   |
| 6        | 1    | Header 1       | Header 1 Routing                                |
| 7        | 1    | Header 2       | `0x02` -> with channel idx                      |
| 8        | 1    | Header 1 Data  | Data                                            |
| 9        | 1    | Header 2 Data  | Data                                            |
| 10\*\*   | 1    | Channel Id     | `0x01` `0x02` variate per message name          |
| 10\* - N | var  | Message Name   | Null-Terminated ASCII string                    |
| N\* + 1  | var  | Value          | Encoded Value [see value format](#value-format) |

> \* +1 Offset when channel id is included
>
> \*\* Optional Position

### Value Format

```s
Format: 01 <size> [<type_id>] <value_bytes>
```

| Byte      | Name    | Description                                                 |
| --------- | ------- | ----------------------------------------------------------- |
| 0x01      | Marker  | Always 0x01 — indicates a value/property descriptor follows |
| Next byte | Size    | Total bytes that follow (type_id byte + value bytes)        |
| Next byte | Type-ID | Data type of the value                                      |
| Remaining | Value   | Raw value data (size - 1 bytes)                             |

#### Value Types

| Size   | Type-ID | Meaning                                     | Size       | Example                                   |
| ------ | ------- | ------------------------------------------- | ---------- | ----------------------------------------- |
| `0x01` | None    | the type byte is the value (used for bools) | 1 byte     | `01 01 02` value=0x02 -> 2                |
| `0x05` | `0x01`  | u32 LittleEndian                            | 4 bytes    | `01 05 01 7f 00 00 00` -> 127             |
| `0x09` | `0x04`  | double64 LittleEndian                       | 8 bytes    | `01 09 04 00 00 00 00 00 00 f0 3f` -> 1.0 |
| `n`    | `0x05`  | string                                      | until `\0` | `01 08 05 31 2e 35 2e 34 0a 00` -> 1.5.4  |

## Events

### FaderLevel

```bash
#First Fader
04 18 00 00 00 01 01 02 00 01 04 66 61 64 65 72 4C 65 76 65 6C 00 01 05 01 7F 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
|  |           |  |  |  |  |  |  |                                |
|  └ len=24    |  |  |  |  |  |  └ faderLevel\0                   └ value=(length: 5 byte, type: 0x01 (u32), value: 0x7f (127))
|              |  |  |  |  |  └ Channel 0x04 -> First Fader
|              |  └----------- Headers Or Flags
|              └ Event Type?
└ Report Id


#Second Fader
04 18 00 00 00 01 01 02 00 01 05 66 61 64 65 72 4C 65 76 65 6C 00 01 05 01 7F 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
|  |           |  |  |  |  |  |  |                                |
|  └ len=24    |  |  |  |  |  |  └ faderLevel\0                   └ value=(length: 5 byte, type: 0x01 (u32), value: 0x7f (127))
|              |  |  |  |  |  └ Channel 0x05 -> Second Fader
|              |  └----------- Headers Or Flags
|              └ Event Type?
└ Report Id
```
