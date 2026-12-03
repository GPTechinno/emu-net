# emu-net

The network around an emulated chip, for the SoC and board emulators built on
[rax](https://github.com/HexRaysSA/rax): `nat::Router` takes the chip's Ethernet frames and
gives it what a home router would.

- **DHCP**: the chip gets its address (10.0.2.15 by default, the gateway 10.0.2.2).
- **ARP**: the gateway answers for itself.
- **DNS**: queries go to the host's resolver.
- **NAT**: other UDP and TCP leave through the host's sockets, the gateway's own address meaning
  the host. TCP goes through smoltcp, which accepts the chip's connections to any address: each
  SYN gets a socket listening on its destination, joined to the host socket opened for it.
- **Port forwarding**: host TCP ports can be carried to the chip.

`tcp` holds what the router shares with other clients of the chip (the smoltcp device that
exchanges frames with the emulator, TCP carried between a smoltcp socket and a host socket), and
`ethernet` the frames themselves. Time is counted in ticks of `TICK_HZ` (2.4 GHz).

It was the network module of [esp32s3-rax](https://github.com/GPTechinno/esp32s3-rax), whose Wi-Fi
access point still puts it behind the chip; the Ethernet boards of
[stm32h7-rax](https://github.com/GPTechinno/stm32h7-rax) take it alone.

## License

Licensed under either of Apache License, Version 2.0 (`LICENSE-APACHE`) or MIT license
(`LICENSE-MIT`) at your option.
