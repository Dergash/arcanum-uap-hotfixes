; the file is for illustrative purposes only to document patch result in-game

; before
0x004C2A0F: jle 0x004C2A51
0x004C2A2B: inc esi
0x004C2A2E: jge 0x004C2A46
0x004C2A44: jl 0x004C2A30

; after
0x004C2A0F: jl 0x004C2A51
0x004C2A2B: nop
0x004C2A2E: je 0x004C2A46
0x004C2A44: je 0x004C2A30
