; the file is for illustrative purposes only to document `patch.rs` result in-game
; starting address is assumed to be allocated at xxxxx00

mov eax,dword ptr ss:[esp+4]   ; load tig_palette_modify argument                                           ; 4 bytes
cmp dword ptr ds:[eax+8],10000 ; compare src_palette with lowest valid Win32 address                        ; 7 bytes
jb xxxxx17                     ; invalid source palette: return                                             ; 2 bytes

sub esp,8                      ; replay instructions overwritten by the detour                              ; 3 bytes
push ebx                       ;                                                                            ; 1 byte
push ebp                       ;                                                                            ; 1 byte
jmp arcanum.533EC5             ; resume original function after its prologue                                ; 5 bytes

ret                            ; xxxxx17, return before entering the function when the source is invalid    ; 1 byte
