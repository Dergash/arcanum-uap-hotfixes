; the file is for illustrative purposes only to document `patch.rs` result in-game
; starting address is assumed to be allocated at xxxxx00

test eax,eax                    ; check whether the object handle was recovered                         ; 2 bytes
jz xxxxx26                      ; failed recovery: follow the original error path                       ; 2 bytes

push 13                         ; OBJ_F_FLAGS                                                           ; 2 bytes
push dword ptr ss:[esp+24]      ; push recovered object handle high dword                               ; 4 bytes
push dword ptr ss:[esp+24]      ; push recovered object handle low dword                                ; 4 bytes
call arcanum.406CA0             ; check whether the recovered object is destroyed                       ; 5 bytes
add esp,C                       ; discard obj_field_int32_get arguments                                 ; 3 bytes
test eax,1                      ; check OF_DESTROYED                                                    ; 5 bytes
jne xxxxx26                     ; destroyed object: follow the original error path                      ; 2 bytes

mov ecx,dword ptr ss:[esp+1C]   ; replay instruction overwritten by the detour                          ; 4 bytes
jmp arcanum.44DDEA              ; resume original successful-recovery flow                              ; 5 bytes

jmp arcanum.44DE35              ; xxxxx26, follow the original recovery error path                      ; 5 bytes
