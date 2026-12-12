	.text
	.file	"my_module"
	.globl	main                            # -- Begin function main
	.p2align	4, 0x90
	.type	main,@function
main:                                   # @main
	.cfi_startproc
# %bb.0:                                # %entry
	pushq	%rbp
	.cfi_def_cfa_offset 16
	.cfi_offset %rbp, -16
	movq	%rsp, %rbp
	.cfi_def_cfa_register %rbp
	pushq	%r15
	pushq	%r14
	pushq	%r13
	pushq	%r12
	pushq	%rbx
	subq	$24, %rsp
	.cfi_offset %rbx, -56
	.cfi_offset %r12, -48
	.cfi_offset %r13, -40
	.cfi_offset %r14, -32
	.cfi_offset %r15, -24
	movq	$0, -48(%rbp)
	movq	$0, -56(%rbp)
	movl	$65, %edi
	callq	putchar@PLT
	movl	$32, %edi
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_2
# %bb.1:                                # %if_true
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_3
.LBB0_2:                                # %if_false
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_3:                                # %if_merge
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_5
# %bb.4:                                # %if_true28
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_6
.LBB0_5:                                # %if_false29
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_6:                                # %if_merge30
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_8
# %bb.7:                                # %if_true53
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_9
.LBB0_8:                                # %if_false54
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_9:                                # %if_merge55
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_11
# %bb.10:                               # %if_true78
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_12
.LBB0_11:                               # %if_false79
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_12:                               # %if_merge80
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_14
# %bb.13:                               # %if_true100
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_15
.LBB0_14:                               # %if_false101
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_15:                               # %if_merge102
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_17
# %bb.16:                               # %if_true122
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_18
.LBB0_17:                               # %if_false123
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_18:                               # %if_merge124
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	je	.LBB0_19
# %bb.20:                               # %if_false145
	incq	-56(%rbp)
	movl	$70, %edi
	jmp	.LBB0_21
.LBB0_19:                               # %if_true144
	incq	-48(%rbp)
	movl	$46, %edi
.LBB0_21:                               # %if_merge146
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_23
# %bb.22:                               # %if_true166
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_24
.LBB0_23:                               # %if_false167
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_24:                               # %if_merge168
	callq	putchar@PLT
	incq	-48(%rbp)
	movl	$46, %edi
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_26
# %bb.25:                               # %if_true210
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_27
.LBB0_26:                               # %if_false211
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_27:                               # %if_merge212
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_29
# %bb.28:                               # %if_true246
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_30
.LBB0_29:                               # %if_false247
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_30:                               # %if_merge248
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_32
# %bb.31:                               # %if_true288
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_33
.LBB0_32:                               # %if_false289
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_33:                               # %if_merge290
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_35
# %bb.34:                               # %if_true314
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_36
.LBB0_35:                               # %if_false315
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_36:                               # %if_merge316
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rbx
	movq	%rbx, %rsp
	movabsq	$9223372036854775807, %rcx      # imm = 0x7FFFFFFFFFFFFFFF
	movq	%rcx, -16(%rax)
	movq	%rsp, %rcx
	leaq	-16(%rcx), %r14
	movq	%r14, %rsp
	movq	-16(%rax), %rdx
	notq	%rdx
	movq	%rdx, -16(%rcx)
	movq	-16(%rax), %rax
	incq	%rax
	cmpq	%rdx, %rax
	jne	.LBB0_38
# %bb.37:                               # %if_true343
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_39
.LBB0_38:                               # %if_false344
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_39:                               # %if_merge345
	callq	putchar@PLT
	movq	(%r14), %rax
	decq	%rax
	cmpq	(%rbx), %rax
	jne	.LBB0_41
# %bb.40:                               # %if_true368
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_42
.LBB0_41:                               # %if_false369
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_42:                               # %if_merge370
	callq	putchar@PLT
	cmpq	$0, (%rbx)
	setg	%al
	jle	.LBB0_44
# %bb.43:                               # %right383
	setg	%cl
	cmpq	$0, (%r14)
	sets	%al
	andb	%cl, %al
.LBB0_44:                               # %merge384
	testb	%al, %al
	je	.LBB0_46
# %bb.45:                               # %if_true394
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_47
.LBB0_46:                               # %if_false395
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_47:                               # %if_merge396
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rbx
	movq	%rbx, %rsp
	movq	$37, -16(%rax)
	movq	%rsp, %rcx
	leaq	-16(%rcx), %r14
	movq	%r14, %rsp
	movq	$5, -16(%rcx)
	movq	-16(%rax), %rcx
	movl	$5, %esi
	movq	%rcx, %rax
	cqto
	idivq	%rsi
	leaq	(%rax,%rax,4), %rax
	addq	%rdx, %rax
	cmpq	%rcx, %rax
	jne	.LBB0_49
# %bb.48:                               # %if_true433
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_50
.LBB0_49:                               # %if_false434
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_50:                               # %if_merge435
	callq	putchar@PLT
	movq	(%rbx), %rax
	movq	%rax, %rcx
	imulq	%rax, %rcx
	movq	(%r14), %rdx
	leaq	(%rax,%rdx), %rsi
	subq	%rdx, %rax
	imulq	%rdx, %rdx
	subq	%rdx, %rcx
	imulq	%rsi, %rax
	cmpq	%rax, %rcx
	jne	.LBB0_52
# %bb.51:                               # %if_true484
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_53
.LBB0_52:                               # %if_false485
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_53:                               # %if_merge486
	callq	putchar@PLT
	movl	$10, %edi
	callq	putchar@PLT
	movl	$66, %edi
	callq	putchar@PLT
	movl	$32, %edi
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_55
# %bb.54:                               # %if_true509
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_56
.LBB0_55:                               # %if_false510
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_56:                               # %if_merge511
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_58
# %bb.57:                               # %if_true531
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_59
.LBB0_58:                               # %if_false532
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_59:                               # %if_merge533
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_61
# %bb.60:                               # %if_true553
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_62
.LBB0_61:                               # %if_false554
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_62:                               # %if_merge555
	callq	putchar@PLT
	incq	-48(%rbp)
	movl	$46, %edi
	callq	putchar@PLT
	incq	-48(%rbp)
	movl	$46, %edi
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_64
# %bb.63:                               # %if_true611
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_65
.LBB0_64:                               # %if_false612
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_65:                               # %if_merge613
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_67
# %bb.66:                               # %if_true633
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_68
.LBB0_67:                               # %if_false634
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_68:                               # %if_merge635
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_70
# %bb.69:                               # %if_true655
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_71
.LBB0_70:                               # %if_false656
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_71:                               # %if_merge657
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	je	.LBB0_72
# %bb.73:                               # %if_false678
	incq	-56(%rbp)
	movl	$70, %edi
	jmp	.LBB0_74
.LBB0_72:                               # %if_true677
	incq	-48(%rbp)
	movl	$46, %edi
.LBB0_74:                               # %if_merge679
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_76
# %bb.75:                               # %if_true702
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_77
.LBB0_76:                               # %if_false703
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_77:                               # %if_merge704
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_79
# %bb.78:                               # %if_true727
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_80
.LBB0_79:                               # %if_false728
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_80:                               # %if_merge729
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_82
# %bb.81:                               # %if_true752
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_83
.LBB0_82:                               # %if_false753
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_83:                               # %if_merge754
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_85
# %bb.84:                               # %if_true777
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_86
.LBB0_85:                               # %if_false778
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_86:                               # %if_merge779
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_88
# %bb.87:                               # %if_true799
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_89
.LBB0_88:                               # %if_false800
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_89:                               # %if_merge801
	callq	putchar@PLT
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rsp
	movq	$123, -16(%rdx)
	movq	%rsp, %rsi
	leaq	-16(%rsi), %rax
	movq	%rax, %rsp
	movq	$456, -16(%rsi)                 # imm = 0x1C8
	movl	$456, %ecx                      # imm = 0x1C8
	xorq	-16(%rdx), %rcx
	movq	%rcx, -16(%rdx)
	xorq	-16(%rsi), %rcx
	movq	%rcx, -16(%rsi)
	xorq	-16(%rdx), %rcx
	movq	%rcx, -16(%rdx)
	cmpq	$456, %rcx                      # imm = 0x1C8
	sete	%dl
	jne	.LBB0_91
# %bb.90:                               # %right830
	xorq	$456, %rcx                      # imm = 0x1C8
	movq	(%rax), %rax
	xorq	$123, %rax
	orq	%rcx, %rax
	sete	%dl
.LBB0_91:                               # %merge831
	testb	%dl, %dl
	je	.LBB0_93
# %bb.92:                               # %if_true844
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_94
.LBB0_93:                               # %if_false845
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_94:                               # %if_merge846
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movl	$3735928559, %edx               # imm = 0xDEADBEEF
	movq	%rdx, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rdx)
	cmpq	$0, (%rax)
	jle	.LBB0_97
	.p2align	4, 0x90
.LBB0_96:                               # %loop_body
                                        # =>This Inner Loop Header: Depth=1
	movq	(%rax), %rdx
	andl	$1, %edx
	addq	%rdx, (%rcx)
	sarq	(%rax)
	cmpq	$0, (%rax)
	jg	.LBB0_96
.LBB0_97:                               # %loop_end
	cmpq	$24, (%rcx)
	jne	.LBB0_99
# %bb.98:                               # %if_true881
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_100
.LBB0_99:                               # %if_false882
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_100:                              # %if_merge883
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movabsq	$1099511627776, %rdx            # imm = 0x10000000000
	movq	%rdx, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rdx)
	cmpq	$2, (%rax)
	jl	.LBB0_103
	.p2align	4, 0x90
.LBB0_102:                              # %loop_body900
                                        # =>This Inner Loop Header: Depth=1
	sarq	(%rax)
	incq	(%rcx)
	cmpq	$2, (%rax)
	jge	.LBB0_102
.LBB0_103:                              # %loop_end901
	cmpq	$40, (%rcx)
	jne	.LBB0_105
# %bb.104:                              # %if_true920
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_106
.LBB0_105:                              # %if_false921
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_106:                              # %if_merge922
	callq	putchar@PLT
	movl	$10, %edi
	callq	putchar@PLT
	movl	$67, %edi
	callq	putchar@PLT
	movl	$32, %edi
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_108
# %bb.107:                              # %if_true948
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_109
.LBB0_108:                              # %if_false949
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_109:                              # %if_merge950
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	je	.LBB0_110
# %bb.111:                              # %if_false967
	incq	-56(%rbp)
	movl	$70, %edi
	jmp	.LBB0_112
.LBB0_110:                              # %if_true966
	incq	-48(%rbp)
	movl	$46, %edi
.LBB0_112:                              # %if_merge968
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	je	.LBB0_113
# %bb.114:                              # %if_false987
	incq	-56(%rbp)
	movl	$70, %edi
	jmp	.LBB0_115
.LBB0_113:                              # %if_true986
	incq	-48(%rbp)
	movl	$46, %edi
.LBB0_115:                              # %if_merge988
	callq	putchar@PLT
	movb	$1, %al
	testb	%al, %al
	testb	%al, %al
	testb	%al, %al
	je	.LBB0_117
# %bb.116:                              # %if_true1025
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_118
.LBB0_117:                              # %if_false1026
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_118:                              # %if_merge1027
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_120
# %bb.119:                              # %if_merge1027
	xorl	%eax, %eax
	testb	%al, %al
	je	.LBB0_120
# %bb.121:                              # %if_false1047
	incq	-56(%rbp)
	movl	$70, %edi
	jmp	.LBB0_122
.LBB0_120:                              # %if_true1046
	incq	-48(%rbp)
	movl	$46, %edi
.LBB0_122:                              # %if_merge1048
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	je	.LBB0_123
# %bb.124:                              # %if_false1066
	incq	-56(%rbp)
	movl	$70, %edi
	jmp	.LBB0_125
.LBB0_123:                              # %if_true1065
	incq	-48(%rbp)
	movl	$46, %edi
.LBB0_125:                              # %if_merge1067
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_127
# %bb.126:                              # %if_true1087
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_128
.LBB0_127:                              # %if_false1088
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_128:                              # %if_merge1089
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_130
# %bb.129:                              # %if_merge1089
	xorl	%eax, %eax
	testb	%al, %al
	je	.LBB0_130
# %bb.131:                              # %if_false1110
	incq	-56(%rbp)
	movl	$70, %edi
	jmp	.LBB0_132
.LBB0_130:                              # %if_true1109
	incq	-48(%rbp)
	movl	$46, %edi
.LBB0_132:                              # %if_merge1111
	callq	putchar@PLT
	movb	$1, %al
	xorl	%ecx, %ecx
	testb	%cl, %cl
	testb	%al, %al
	je	.LBB0_134
# %bb.133:                              # %if_true1142
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_135
.LBB0_134:                              # %if_false1143
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_135:                              # %if_merge1144
	callq	putchar@PLT
	movb	$1, %al
	xorl	%ecx, %ecx
	testb	%cl, %cl
	testb	%al, %al
	je	.LBB0_137
# %bb.136:                              # %if_true1175
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_138
.LBB0_137:                              # %if_false1176
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_138:                              # %if_merge1177
	callq	putchar@PLT
	movb	$1, %al
	xorl	%ecx, %ecx
	testb	%cl, %cl
	jne	.LBB0_140
# %bb.139:                              # %right1190
	movl	$20, %eax
	cmpq	$20, %rax
	setge	%al
.LBB0_140:                              # %merge1191
	testb	%al, %al
	je	.LBB0_142
# %bb.141:                              # %if_true1216
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_143
.LBB0_142:                              # %if_false1217
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_143:                              # %if_merge1218
	callq	putchar@PLT
	incq	-48(%rbp)
	movl	$46, %edi
	callq	putchar@PLT
	xorl	%eax, %eax
	testb	%al, %al
	movb	$1, %al
	testb	%al, %al
	jne	.LBB0_145
# %bb.144:                              # %if_true1266
	incq	-56(%rbp)
	movl	$70, %edi
	jmp	.LBB0_146
.LBB0_145:                              # %if_false1267
	incq	-48(%rbp)
	movl	$46, %edi
.LBB0_146:                              # %if_merge1268
	callq	putchar@PLT
	movb	$1, %al
	testb	%al, %al
	testb	%al, %al
	testb	%al, %al
	je	.LBB0_148
# %bb.147:                              # %if_true1320
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_149
.LBB0_148:                              # %if_false1321
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_149:                              # %if_merge1322
	callq	putchar@PLT
	movl	$10, %edi
	callq	putchar@PLT
	movl	$68, %edi
	callq	putchar@PLT
	movl	$32, %edi
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rbx
	movq	%rbx, %rsp
	movq	$0, -16(%rax)
	movb	$1, %al
	testb	%al, %al
	jne	.LBB0_151
# %bb.150:                              # %if_true1350
	addq	$1000, (%rbx)                   # imm = 0x3E8
.LBB0_151:                              # %if_merge1352
	cmpq	$0, (%rbx)
	je	.LBB0_152
# %bb.153:                              # %if_false1364
	incq	-56(%rbp)
	movl	$70, %edi
	jmp	.LBB0_154
.LBB0_152:                              # %if_true1363
	incq	-48(%rbp)
	movl	$46, %edi
.LBB0_154:                              # %if_merge1365
	callq	putchar@PLT
	movq	(%rbx), %rax
	incq	%rax
	movq	%rax, (%rbx)
	xorl	%ecx, %ecx
	testb	%cl, %cl
	jne	.LBB0_157
# %bb.155:                              # %if_merge1365
	testq	%rax, %rax
	jle	.LBB0_157
# %bb.156:                              # %if_true1391
	addq	$1000, (%rbx)                   # imm = 0x3E8
.LBB0_157:                              # %if_merge1393
	cmpq	$1001, (%rbx)                   # imm = 0x3E9
	jne	.LBB0_159
# %bb.158:                              # %if_true1404
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_160
.LBB0_159:                              # %if_false1405
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_160:                              # %if_merge1406
	callq	putchar@PLT
	movq	$0, (%rbx)
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_162
# %bb.161:                              # %if_true1432
	addq	$10, (%rbx)
.LBB0_162:                              # %if_merge1434
	cmpq	$10, (%rbx)
	jne	.LBB0_164
# %bb.163:                              # %if_true1445
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_165
.LBB0_164:                              # %if_false1446
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_165:                              # %if_merge1447
	callq	putchar@PLT
	movq	$1, (%rbx)
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_167
# %bb.166:                              # %if_merge1447
	movl	$1, %eax
	testq	$1, %rax
	jg	.LBB0_167
# %bb.168:                              # %if_merge1475
	cmpq	$11, (%rbx)
	jne	.LBB0_170
.LBB0_169:                              # %if_true1486
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_171
.LBB0_167:                              # %if_true1473
	addq	$10, (%rbx)
	cmpq	$11, (%rbx)
	je	.LBB0_169
.LBB0_170:                              # %if_false1487
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_171:                              # %if_merge1488
	callq	putchar@PLT
	movq	$1, (%rbx)
	movb	$1, %al
	testb	%al, %al
	jne	.LBB0_172
# %bb.173:                              # %right1501
	movl	$1, %eax
	cmpq	$101, %rax
	setge	%cl
	movq	(%rbx), %rax
	addq	$10, %rax
	movq	%rax, (%rbx)
	testq	%rax, %rax
	setg	%al
	andb	%cl, %al
	testb	%al, %al
	jne	.LBB0_175
	jmp	.LBB0_176
.LBB0_172:
	xorl	%eax, %eax
	testb	%al, %al
	je	.LBB0_176
.LBB0_175:                              # %if_true1523
	addq	$1000, (%rbx)                   # imm = 0x3E8
.LBB0_176:                              # %if_merge1525
	cmpq	$1, (%rbx)
	jne	.LBB0_178
# %bb.177:                              # %if_true1536
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_179
.LBB0_178:                              # %if_false1537
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_179:                              # %if_merge1538
	callq	putchar@PLT
	movq	$1, (%rbx)
	movb	$1, %al
	testb	%al, %al
	je	.LBB0_180
# %bb.183:                              # %merge1552
	testb	%al, %al
	jne	.LBB0_184
.LBB0_185:                              # %if_merge1588
	cmpq	$1001, (%rbx)                   # imm = 0x3E9
	jne	.LBB0_187
.LBB0_186:                              # %if_true1599
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_188
.LBB0_180:                              # %right1551
	movl	$1, %eax
	movq	(%rbx), %rcx
	addq	$10, %rcx
	movq	%rcx, (%rbx)
	testq	%rcx, %rcx
	setg	%cl
	jle	.LBB0_182
# %bb.181:                              # %right1562
	setg	%dl
	movq	(%rbx), %rcx
	addq	$100, %rcx
	movq	%rcx, (%rbx)
	testq	%rcx, %rcx
	setg	%cl
	andb	%dl, %cl
.LBB0_182:                              # %merge1563
	testq	%rax, %rax
	setg	%al
	orb	%cl, %al
	testb	%al, %al
	je	.LBB0_185
.LBB0_184:                              # %if_true1586
	addq	$1000, (%rbx)                   # imm = 0x3E8
	cmpq	$1001, (%rbx)                   # imm = 0x3E9
	je	.LBB0_186
.LBB0_187:                              # %if_false1600
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_188:                              # %if_merge1601
	callq	putchar@PLT
	movq	$1, (%rbx)
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_192
# %bb.189:                              # %right1614
	movl	$1, %eax
	movq	(%rbx), %rcx
	addq	$10, %rcx
	movq	%rcx, (%rbx)
	testq	%rcx, %rcx
	setg	%cl
	jle	.LBB0_191
# %bb.190:                              # %right1625
	setg	%dl
	movq	(%rbx), %rcx
	addq	$100, %rcx
	movq	%rcx, (%rbx)
	testq	%rcx, %rcx
	setg	%cl
	andb	%dl, %cl
.LBB0_191:                              # %merge1626
	testq	%rax, %rax
	sets	%al
	orb	%cl, %al
.LBB0_192:                              # %merge1615
	testb	%al, %al
	je	.LBB0_194
# %bb.193:                              # %if_true1649
	addq	$1000, (%rbx)                   # imm = 0x3E8
.LBB0_194:                              # %if_merge1651
	cmpq	$1111, (%rbx)                   # imm = 0x457
	jne	.LBB0_196
# %bb.195:                              # %if_true1662
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_197
.LBB0_196:                              # %if_false1663
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_197:                              # %if_merge1664
	callq	putchar@PLT
	movq	$1, (%rbx)
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_202
# %bb.198:                              # %right1677
	movl	$1, %eax
	movq	(%rbx), %rcx
	addq	$10, %rcx
	movq	%rcx, (%rbx)
	testq	%rcx, %rcx
	js	.LBB0_200
# %bb.199:
	shrq	$63, %rcx
	jmp	.LBB0_201
.LBB0_200:                              # %right1688
	sets	%dl
	movq	(%rbx), %rcx
	addq	$100, %rcx
	movq	%rcx, (%rbx)
	testq	%rcx, %rcx
	setg	%cl
	andb	%dl, %cl
.LBB0_201:                              # %merge1689
	testq	%rax, %rax
	sets	%al
	orb	%cl, %al
.LBB0_202:                              # %merge1678
	testb	%al, %al
	je	.LBB0_204
# %bb.203:                              # %if_true1712
	addq	$1000, (%rbx)                   # imm = 0x3E8
.LBB0_204:                              # %if_merge1714
	cmpq	$11, (%rbx)
	jne	.LBB0_206
# %bb.205:                              # %if_true1725
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_207
.LBB0_206:                              # %if_false1726
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_207:                              # %if_merge1727
	callq	putchar@PLT
	movq	$1, (%rbx)
	xorl	%eax, %eax
	testb	%al, %al
	je	.LBB0_208
# %bb.209:                              # %merge1743
	testb	%al, %al
	je	.LBB0_210
.LBB0_211:                              # %merge1741
	testb	%al, %al
	jne	.LBB0_212
.LBB0_213:                              # %if_merge1777
	cmpq	$1007, (%rbx)                   # imm = 0x3EF
	jne	.LBB0_215
.LBB0_214:                              # %if_true1788
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_216
.LBB0_208:                              # %right1742
	movl	$1, %eax
	cmpq	$6, %rax
	setge	%cl
	movq	(%rbx), %rax
	addq	$2, %rax
	movq	%rax, (%rbx)
	cmpq	$6, %rax
	setge	%al
	orb	%cl, %al
	testb	%al, %al
	jne	.LBB0_211
.LBB0_210:                              # %right1740
	movq	(%rbx), %rcx
	addq	$4, %rcx
	movq	%rcx, (%rbx)
	cmpq	$6, %rcx
	setge	%cl
	orb	%cl, %al
	testb	%al, %al
	je	.LBB0_213
.LBB0_212:                              # %if_true1775
	addq	$1000, (%rbx)                   # imm = 0x3E8
	cmpq	$1007, (%rbx)                   # imm = 0x3EF
	je	.LBB0_214
.LBB0_215:                              # %if_false1789
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_216:                              # %if_merge1790
	callq	putchar@PLT
	movq	$0, (%rbx)
	movb	$1, %al
	xorl	%ecx, %ecx
	testb	%cl, %cl
	je	.LBB0_217
# %bb.218:                              # %merge1804
	testb	%al, %al
	je	.LBB0_220
.LBB0_219:                              # %if_true1826
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_221
.LBB0_217:                              # %right1803
	cmpq	$0, (%rbx)
	sete	%al
	testb	%al, %al
	jne	.LBB0_219
.LBB0_220:                              # %if_false1827
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_221:                              # %if_merge1828
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rbx
	movq	%rbx, %rsp
	movq	$1, -16(%rax)
	movb	$1, %al
	testb	%al, %al
	je	.LBB0_223
# %bb.222:                              # %right1843
	movl	$1, %eax
	testq	$1, %rax
	setg	%cl
	movq	(%rbx), %rax
	leaq	(%rax,%rax,4), %rax
	leaq	2(%rax,%rax), %rax
	movq	%rax, (%rbx)
	testq	%rax, %rax
	setg	%al
	andb	%cl, %al
.LBB0_223:                              # %merge1844
	testb	%al, %al
	jne	.LBB0_224
# %bb.225:                              # %merge1842
	testb	%al, %al
	jne	.LBB0_226
.LBB0_227:                              # %if_merge1889
	cmpq	$1234, (%rbx)                   # imm = 0x4D2
	jne	.LBB0_229
.LBB0_228:                              # %if_true1904
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_230
.LBB0_224:                              # %right1841
	movq	(%rbx), %rcx
	leaq	(%rcx,%rcx,4), %rcx
	leaq	3(%rcx,%rcx), %rcx
	movq	%rcx, (%rbx)
	testq	%rcx, %rcx
	setg	%cl
	andb	%cl, %al
	testb	%al, %al
	je	.LBB0_227
.LBB0_226:                              # %if_true1887
	movq	(%rbx), %rax
	leaq	(%rax,%rax,4), %rax
	leaq	4(%rax,%rax), %rax
	movq	%rax, (%rbx)
	cmpq	$1234, (%rbx)                   # imm = 0x4D2
	je	.LBB0_228
.LBB0_229:                              # %if_false1905
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_230:                              # %if_merge1906
	callq	putchar@PLT
	movq	$1, (%rbx)
	movb	$1, %al
	testb	%al, %al
	je	.LBB0_232
# %bb.231:                              # %right1921
	movl	$1, %eax
	testq	$1, %rax
	setg	%cl
	movq	(%rbx), %rax
	leaq	(%rax,%rax,4), %rax
	addq	%rax, %rax
	addq	$2, %rax
	movq	%rax, (%rbx)
	sets	%al
	andb	%cl, %al
.LBB0_232:                              # %merge1922
	testb	%al, %al
	jne	.LBB0_233
# %bb.234:                              # %merge1920
	testb	%al, %al
	jne	.LBB0_235
.LBB0_236:                              # %if_merge1968
	cmpq	$12, (%rbx)
	jne	.LBB0_238
.LBB0_237:                              # %if_true1983
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_239
.LBB0_233:                              # %right1919
	movq	(%rbx), %rcx
	leaq	(%rcx,%rcx,4), %rcx
	leaq	3(%rcx,%rcx), %rcx
	movq	%rcx, (%rbx)
	testq	%rcx, %rcx
	setg	%cl
	andb	%cl, %al
	testb	%al, %al
	je	.LBB0_236
.LBB0_235:                              # %if_true1966
	movq	(%rbx), %rax
	leaq	(%rax,%rax,4), %rax
	leaq	4(%rax,%rax), %rax
	movq	%rax, (%rbx)
	cmpq	$12, (%rbx)
	je	.LBB0_237
.LBB0_238:                              # %if_false1984
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_239:                              # %if_merge1985
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rbx
	movq	%rbx, %rsp
	movq	$0, -16(%rax)
	movb	$1, %al
	testb	%al, %al
	testb	%al, %al
	jne	.LBB0_241
# %bb.240:                              # %if_true2014
	incq	-56(%rbp)
	movl	$70, %edi
	jmp	.LBB0_242
.LBB0_241:                              # %if_false2015
	incq	-48(%rbp)
	movl	$46, %edi
.LBB0_242:                              # %if_merge2016
	callq	putchar@PLT
	cmpq	$0, (%rbx)
	sete	%al
	je	.LBB0_244
# %bb.243:                              # %right2029
	sete	%cl
	movl	$100, %eax
	xorl	%edx, %edx
	idivq	(%rbx)
	cmpq	$6, %rax
	setge	%al
	orb	%cl, %al
.LBB0_244:                              # %merge2030
	testb	%al, %al
	je	.LBB0_246
# %bb.245:                              # %if_true2047
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_247
.LBB0_246:                              # %if_false2048
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_247:                              # %if_merge2049
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	.p2align	4, 0x90
.LBB0_248:                              # %loop_condition2062
                                        # =>This Inner Loop Header: Depth=1
	cmpq	$10, (%rax)
	setl	%cl
	jge	.LBB0_250
# %bb.249:                              # %right2065
                                        #   in Loop: Header=BB0_248 Depth=1
	setl	%dl
	movq	(%rax), %rcx
	imulq	%rcx, %rcx
	cmpq	$50, %rcx
	setl	%cl
	andb	%dl, %cl
.LBB0_250:                              # %merge2066
                                        #   in Loop: Header=BB0_248 Depth=1
	testb	%cl, %cl
	je	.LBB0_253
# %bb.251:                              # %loop_body2063
                                        #   in Loop: Header=BB0_248 Depth=1
	incq	(%rax)
	jmp	.LBB0_248
.LBB0_253:                              # %loop_end2064
	cmpq	$8, (%rax)
	jne	.LBB0_254
# %bb.252:                              # %if_true2093
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_255
.LBB0_254:                              # %if_false2094
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_255:                              # %if_merge2095
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %rsi
	movq	%rsi, %rsp
	movq	$0, -16(%rax)
	jmp	.LBB0_256
	.p2align	4, 0x90
.LBB0_261:                              # %if_merge2135
                                        #   in Loop: Header=BB0_256 Depth=1
	incq	(%rsi)
.LBB0_256:                              # %loop_condition2108
                                        # =>This Inner Loop Header: Depth=1
	cmpq	$19, (%rsi)
	jg	.LBB0_263
# %bb.257:                              # %loop_body2109
                                        #   in Loop: Header=BB0_256 Depth=1
	cmpq	$0, (%rsi)
	setne	%al
	je	.LBB0_259
# %bb.258:                              # %right2115
                                        #   in Loop: Header=BB0_256 Depth=1
	setne	%dil
	movl	$60, %eax
	xorl	%edx, %edx
	idivq	(%rsi)
	testq	%rdx, %rdx
	sete	%al
	andb	%dil, %al
.LBB0_259:                              # %merge2116
                                        #   in Loop: Header=BB0_256 Depth=1
	testb	%al, %al
	je	.LBB0_261
# %bb.260:                              # %if_true2133
                                        #   in Loop: Header=BB0_256 Depth=1
	incq	(%rcx)
	jmp	.LBB0_261
.LBB0_263:                              # %loop_end2110
	cmpq	$9, (%rcx)
	jne	.LBB0_264
# %bb.262:                              # %if_true2150
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_265
.LBB0_264:                              # %if_false2151
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_265:                              # %if_merge2152
	callq	putchar@PLT
	movl	$10, %edi
	callq	putchar@PLT
	movl	$69, %edi
	callq	putchar@PLT
	movl	$32, %edi
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$1, -16(%rdx)
	cmpq	$100, (%rcx)
	jg	.LBB0_268
	.p2align	4, 0x90
.LBB0_267:                              # %loop_body2169
                                        # =>This Inner Loop Header: Depth=1
	movq	(%rcx), %rdx
	addq	%rdx, (%rax)
	incq	(%rcx)
	cmpq	$100, (%rcx)
	jle	.LBB0_267
.LBB0_268:                              # %loop_end2170
	cmpq	$5050, (%rax)                   # imm = 0x13BA
	jne	.LBB0_270
# %bb.269:                              # %if_true2189
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_271
.LBB0_270:                              # %if_false2190
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_271:                              # %if_merge2191
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$10, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rdx)
	cmpq	$0, (%rax)
	jle	.LBB0_274
	.p2align	4, 0x90
.LBB0_273:                              # %loop_body2205
                                        # =>This Inner Loop Header: Depth=1
	movq	(%rax), %rdx
	imulq	%rdx, %rdx
	addq	%rdx, (%rcx)
	decq	(%rax)
	cmpq	$0, (%rax)
	jg	.LBB0_273
.LBB0_274:                              # %loop_end2206
	movq	(%rcx), %rcx
	cmpq	$385, %rcx                      # imm = 0x181
	sete	%dl
	jne	.LBB0_276
# %bb.275:                              # %right2226
	xorq	$385, %rcx                      # imm = 0x181
	orq	(%rax), %rcx
	sete	%dl
.LBB0_276:                              # %merge2227
	testb	%dl, %dl
	je	.LBB0_278
# %bb.277:                              # %if_true2240
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_279
.LBB0_278:                              # %if_false2241
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_279:                              # %if_merge2242
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$1, -16(%rdx)
	jmp	.LBB0_280
	.p2align	4, 0x90
.LBB0_284:                              # %loop_end2264
                                        #   in Loop: Header=BB0_280 Depth=1
	incq	(%rcx)
.LBB0_280:                              # %loop_condition2255
                                        # =>This Loop Header: Depth=1
                                        #     Child Loop BB0_283 Depth 2
	cmpq	$10, (%rcx)
	jg	.LBB0_286
# %bb.281:                              # %loop_body2256
                                        #   in Loop: Header=BB0_280 Depth=1
	movq	%rsp, %rsi
	leaq	-16(%rsi), %rdx
	movq	%rdx, %rsp
	movq	$1, -16(%rsi)
	cmpq	$10, (%rdx)
	jg	.LBB0_284
	.p2align	4, 0x90
.LBB0_283:                              # %loop_body2263
                                        #   Parent Loop BB0_280 Depth=1
                                        # =>  This Inner Loop Header: Depth=2
	movq	(%rcx), %rsi
	imulq	(%rdx), %rsi
	addq	%rsi, (%rax)
	incq	(%rdx)
	cmpq	$10, (%rdx)
	jle	.LBB0_283
	jmp	.LBB0_284
.LBB0_286:                              # %loop_end2257
	cmpq	$3025, (%rax)                   # imm = 0xBD1
	jne	.LBB0_287
# %bb.285:                              # %if_true2294
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_288
.LBB0_287:                              # %if_false2295
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_288:                              # %if_merge2296
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rdx)
	jmp	.LBB0_289
	.p2align	4, 0x90
.LBB0_293:                              # %loop_end2318
                                        #   in Loop: Header=BB0_289 Depth=1
	incq	(%rcx)
.LBB0_289:                              # %loop_condition2309
                                        # =>This Loop Header: Depth=1
                                        #     Child Loop BB0_291 Depth 2
	cmpq	$9, (%rcx)
	jg	.LBB0_295
# %bb.290:                              # %loop_body2310
                                        #   in Loop: Header=BB0_289 Depth=1
	movq	%rsp, %rsi
	leaq	-16(%rsi), %rdx
	movq	%rdx, %rsp
	movq	$0, -16(%rsi)
	.p2align	4, 0x90
.LBB0_291:                              # %loop_condition2316
                                        #   Parent Loop BB0_289 Depth=1
                                        # =>  This Inner Loop Header: Depth=2
	movq	(%rdx), %rsi
	cmpq	(%rcx), %rsi
	jge	.LBB0_293
# %bb.292:                              # %loop_body2317
                                        #   in Loop: Header=BB0_291 Depth=2
	incq	(%rax)
	incq	(%rdx)
	jmp	.LBB0_291
.LBB0_295:                              # %loop_end2311
	cmpq	$45, (%rax)
	jne	.LBB0_296
# %bb.294:                              # %if_true2343
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_297
.LBB0_296:                              # %if_false2344
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_297:                              # %if_merge2345
	callq	putchar@PLT
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$100, -16(%rdx)
	movq	%rsp, %rsi
	leaq	-16(%rsi), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rsi)
	movq	$0, -16(%rdx)
	cmpq	$4, (%rcx)
	jg	.LBB0_300
	.p2align	4, 0x90
.LBB0_299:                              # %loop_body2359
                                        # =>This Inner Loop Header: Depth=1
	incq	(%rax)
	incq	(%rcx)
	cmpq	$4, (%rcx)
	jle	.LBB0_299
.LBB0_300:                              # %loop_end2360
	movq	(%rcx), %rcx
	cmpq	$5, %rcx
	sete	%dl
	jne	.LBB0_302
# %bb.301:                              # %right2374
	xorq	$5, %rcx
	movq	(%rax), %rax
	xorq	$5, %rax
	orq	%rcx, %rax
	sete	%dl
.LBB0_302:                              # %merge2375
	testb	%dl, %dl
	je	.LBB0_304
# %bb.303:                              # %if_true2388
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_305
.LBB0_304:                              # %if_false2389
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_305:                              # %if_merge2390
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	cmpq	$9, (%rax)
	jg	.LBB0_308
	.p2align	4, 0x90
.LBB0_307:                              # %loop_body2404
                                        # =>This Inner Loop Header: Depth=1
	incq	(%rax)
	cmpq	$9, (%rax)
	jle	.LBB0_307
.LBB0_308:                              # %loop_end2405
	cmpq	$10, (%rax)
	jne	.LBB0_310
# %bb.309:                              # %if_true2420
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_311
.LBB0_310:                              # %if_false2421
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_311:                              # %if_merge2422
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$10, -16(%rdx)
	cmpq	$4, (%rcx)
	jg	.LBB0_314
	.p2align	4, 0x90
.LBB0_313:                              # %loop_body2446
                                        # =>This Inner Loop Header: Depth=1
	incq	(%rax)
	incq	(%rcx)
	cmpq	$4, (%rcx)
	jle	.LBB0_313
.LBB0_314:                              # %loop_end2447
	cmpq	$0, (%rax)
	je	.LBB0_315
# %bb.316:                              # %if_false2471
	incq	-56(%rbp)
	movl	$70, %edi
	jmp	.LBB0_317
.LBB0_315:                              # %if_true2470
	incq	-48(%rbp)
	movl	$46, %edi
.LBB0_317:                              # %if_merge2472
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rdx)
	cmpq	$9, (%rcx)
	jg	.LBB0_320
	.p2align	4, 0x90
.LBB0_319:                              # %loop_body2486
                                        # =>This Inner Loop Header: Depth=1
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rsp
	movq	(%rcx), %rsi
	imulq	%rsi, %rsi
	movq	%rsi, -16(%rdx)
	movq	%rsp, %rsi
	leaq	-16(%rsi), %rsp
	movq	-16(%rdx), %rdx
	imulq	(%rcx), %rdx
	movq	%rdx, -16(%rsi)
	addq	%rdx, (%rax)
	incq	(%rcx)
	cmpq	$9, (%rcx)
	jle	.LBB0_319
.LBB0_320:                              # %loop_end2487
	cmpq	$2025, (%rax)                   # imm = 0x7E9
	jne	.LBB0_322
# %bb.321:                              # %if_true2517
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_323
.LBB0_322:                              # %if_false2518
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_323:                              # %if_merge2519
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rdx)
	jmp	.LBB0_324
	.p2align	4, 0x90
.LBB0_611:                              # %loop_end2546
                                        #   in Loop: Header=BB0_324 Depth=1
	incq	(%rcx)
.LBB0_324:                              # %loop_condition2532
                                        # =>This Loop Header: Depth=1
                                        #     Child Loop BB0_326 Depth 2
                                        #       Child Loop BB0_329 Depth 3
	cmpq	$9, (%rcx)
	jg	.LBB0_332
# %bb.325:                              # %loop_body2533
                                        #   in Loop: Header=BB0_324 Depth=1
	movq	%rsp, %rsi
	leaq	-16(%rsi), %rdx
	movq	%rdx, %rsp
	movq	(%rcx), %rdi
	incq	%rdi
	movq	%rdi, -16(%rsi)
	jmp	.LBB0_326
	.p2align	4, 0x90
.LBB0_330:                              # %loop_end2558
                                        #   in Loop: Header=BB0_326 Depth=2
	incq	(%rdx)
.LBB0_326:                              # %loop_condition2544
                                        #   Parent Loop BB0_324 Depth=1
                                        # =>  This Loop Header: Depth=2
                                        #       Child Loop BB0_329 Depth 3
	cmpq	$9, (%rdx)
	jg	.LBB0_611
# %bb.327:                              # %loop_body2545
                                        #   in Loop: Header=BB0_326 Depth=2
	movq	%rsp, %rdi
	leaq	-16(%rdi), %rsi
	movq	%rsi, %rsp
	movq	(%rdx), %r8
	incq	%r8
	movq	%r8, -16(%rdi)
	cmpq	$9, (%rsi)
	jg	.LBB0_330
	.p2align	4, 0x90
.LBB0_329:                              # %loop_body2557
                                        #   Parent Loop BB0_324 Depth=1
                                        #     Parent Loop BB0_326 Depth=2
                                        # =>    This Inner Loop Header: Depth=3
	incq	(%rax)
	incq	(%rsi)
	cmpq	$9, (%rsi)
	jle	.LBB0_329
	jmp	.LBB0_330
.LBB0_332:                              # %loop_end2534
	cmpq	$120, (%rax)
	jne	.LBB0_333
# %bb.331:                              # %if_true2587
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_334
.LBB0_333:                              # %if_false2588
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_334:                              # %if_merge2589
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$1, -16(%rdx)
	jmp	.LBB0_335
	.p2align	4, 0x90
.LBB0_612:                              # %loop_end2616
                                        #   in Loop: Header=BB0_335 Depth=1
	incq	(%rcx)
.LBB0_335:                              # %loop_condition2602
                                        # =>This Loop Header: Depth=1
                                        #     Child Loop BB0_337 Depth 2
                                        #       Child Loop BB0_339 Depth 3
	cmpq	$30, (%rcx)
	jg	.LBB0_346
# %bb.336:                              # %loop_body2603
                                        #   in Loop: Header=BB0_335 Depth=1
	movq	%rsp, %rsi
	leaq	-16(%rsi), %rdx
	movq	%rdx, %rsp
	movq	(%rcx), %rdi
	incq	%rdi
	movq	%rdi, -16(%rsi)
	jmp	.LBB0_337
	.p2align	4, 0x90
.LBB0_613:                              # %loop_end2628
                                        #   in Loop: Header=BB0_337 Depth=2
	incq	(%rdx)
.LBB0_337:                              # %loop_condition2614
                                        #   Parent Loop BB0_335 Depth=1
                                        # =>  This Loop Header: Depth=2
                                        #       Child Loop BB0_339 Depth 3
	cmpq	$30, (%rdx)
	jg	.LBB0_612
# %bb.338:                              # %loop_body2615
                                        #   in Loop: Header=BB0_337 Depth=2
	movq	%rsp, %rdi
	leaq	-16(%rdi), %rsi
	movq	%rsi, %rsp
	movq	(%rdx), %r8
	incq	%r8
	movq	%r8, -16(%rdi)
	jmp	.LBB0_339
	.p2align	4, 0x90
.LBB0_344:                              # %if_merge2691
                                        #   in Loop: Header=BB0_339 Depth=3
	incq	(%rsi)
.LBB0_339:                              # %loop_condition2626
                                        #   Parent Loop BB0_335 Depth=1
                                        #     Parent Loop BB0_337 Depth=2
                                        # =>    This Inner Loop Header: Depth=3
	cmpq	$31, (%rsi)
	setl	%dil
	jge	.LBB0_341
# %bb.340:                              # %right2629
                                        #   in Loop: Header=BB0_339 Depth=3
	setl	%r8b
	movq	(%rsi), %rdi
	imulq	%rdi, %rdi
	movq	(%rcx), %r9
	imulq	%r9, %r9
	movq	(%rdx), %r10
	imulq	%r10, %r10
	addq	%r9, %r10
	cmpq	%r10, %rdi
	setle	%dil
	andb	%r8b, %dil
.LBB0_341:                              # %merge2630
                                        #   in Loop: Header=BB0_339 Depth=3
	testb	%dil, %dil
	je	.LBB0_613
# %bb.342:                              # %loop_body2627
                                        #   in Loop: Header=BB0_339 Depth=3
	movq	(%rcx), %rdi
	imulq	%rdi, %rdi
	movq	(%rdx), %r8
	imulq	%r8, %r8
	addq	%rdi, %r8
	movq	(%rsi), %rdi
	imulq	%rdi, %rdi
	cmpq	%rdi, %r8
	jne	.LBB0_344
# %bb.343:                              # %if_true2689
                                        #   in Loop: Header=BB0_339 Depth=3
	incq	(%rax)
	jmp	.LBB0_344
.LBB0_346:                              # %loop_end2604
	cmpq	$11, (%rax)
	jne	.LBB0_347
# %bb.345:                              # %if_true2716
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_348
.LBB0_347:                              # %if_false2717
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_348:                              # %if_merge2718
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	cmpq	$2, (%rax)
	jg	.LBB0_351
	.p2align	4, 0x90
.LBB0_350:                              # %loop_body2732
                                        # =>This Inner Loop Header: Depth=1
	incq	(%rax)
	cmpq	$2, (%rax)
	jle	.LBB0_350
.LBB0_351:                              # %loop_end2733
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rdx)
	cmpq	$2, (%rcx)
	jg	.LBB0_354
	.p2align	4, 0x90
.LBB0_353:                              # %loop_body2744
                                        # =>This Inner Loop Header: Depth=1
	incq	(%rax)
	incq	(%rcx)
	cmpq	$2, (%rcx)
	jle	.LBB0_353
.LBB0_354:                              # %loop_end2745
	cmpq	$6, (%rax)
	jne	.LBB0_356
# %bb.355:                              # %if_true2765
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_357
.LBB0_356:                              # %if_false2766
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_357:                              # %if_merge2767
	callq	putchar@PLT
	movl	$10, %edi
	callq	putchar@PLT
	movl	$70, %edi
	callq	putchar@PLT
	movl	$32, %edi
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$27, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rdx)
	cmpq	$1, (%rax)
	jne	.LBB0_359
	jmp	.LBB0_363
	.p2align	4, 0x90
.LBB0_360:                              # %if_true2799
                                        #   in Loop: Header=BB0_359 Depth=1
	movq	(%rax), %rdx
	movq	%rdx, %rsi
	shrq	$63, %rsi
	addq	%rdx, %rsi
	sarq	%rsi
	movq	%rsi, (%rax)
	incq	(%rcx)
	cmpq	$1, (%rax)
	je	.LBB0_363
.LBB0_359:                              # %loop_body2784
                                        # =>This Inner Loop Header: Depth=1
	movq	(%rax), %rdx
	movq	%rdx, %rsi
	shrq	$63, %rsi
	addq	%rdx, %rsi
	andq	$-2, %rsi
	cmpq	%rsi, %rdx
	je	.LBB0_360
# %bb.361:                              # %if_false2800
                                        #   in Loop: Header=BB0_359 Depth=1
	movq	(%rax), %rdx
	leaq	1(%rdx,%rdx,2), %rdx
	movq	%rdx, (%rax)
	incq	(%rcx)
	cmpq	$1, (%rax)
	jne	.LBB0_359
.LBB0_363:                              # %loop_end2785
	cmpq	$111, (%rcx)
	jne	.LBB0_364
# %bb.362:                              # %if_true2825
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_365
.LBB0_364:                              # %if_false2826
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_365:                              # %if_merge2827
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rcx
	movq	%rcx, %rsp
	movq	$1071, -16(%rax)                # imm = 0x42F
	movq	%rsp, %rax
	leaq	-16(%rax), %rsi
	movq	%rsi, %rsp
	movq	$462, -16(%rax)                 # imm = 0x1CE
	cmpq	$0, (%rsi)
	je	.LBB0_368
	.p2align	4, 0x90
.LBB0_367:                              # %loop_body2841
                                        # =>This Inner Loop Header: Depth=1
	movq	%rsp, %rdi
	leaq	-16(%rdi), %rsp
	movq	(%rcx), %rax
	cqto
	idivq	(%rsi)
	movq	%rdx, -16(%rdi)
	movq	(%rsi), %rax
	movq	%rax, (%rcx)
	movq	-16(%rdi), %rax
	movq	%rax, (%rsi)
	cmpq	$0, (%rsi)
	jne	.LBB0_367
.LBB0_368:                              # %loop_end2842
	cmpq	$21, (%rcx)
	jne	.LBB0_370
# %bb.369:                              # %if_true2858
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_371
.LBB0_370:                              # %if_false2859
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_371:                              # %if_merge2860
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %rsi
	movq	%rsi, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %rdi
	movq	%rdi, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %r8
	movq	%r8, %rsp
	movq	$2, -16(%rax)
	jmp	.LBB0_372
	.p2align	4, 0x90
.LBB0_382:                              # %if_merge2926
                                        #   in Loop: Header=BB0_372 Depth=1
	incq	(%r8)
.LBB0_372:                              # %loop_condition2873
                                        # =>This Loop Header: Depth=1
                                        #     Child Loop BB0_374 Depth 2
	cmpq	$999, (%r8)                     # imm = 0x3E7
	jg	.LBB0_384
# %bb.373:                              # %loop_body2874
                                        #   in Loop: Header=BB0_372 Depth=1
	movq	$1, (%rsi)
	movq	$2, (%rdi)
	jmp	.LBB0_374
	.p2align	4, 0x90
.LBB0_379:                              # %if_merge2913
                                        #   in Loop: Header=BB0_374 Depth=2
	incq	(%rdi)
.LBB0_374:                              # %loop_condition2880
                                        #   Parent Loop BB0_372 Depth=1
                                        # =>  This Inner Loop Header: Depth=2
	movq	(%rdi), %rax
	imulq	%rax, %rax
	cmpq	(%r8), %rax
	setle	%al
	jg	.LBB0_376
# %bb.375:                              # %right2883
                                        #   in Loop: Header=BB0_374 Depth=2
	setle	%dl
	cmpq	$1, (%rsi)
	sete	%al
	andb	%dl, %al
.LBB0_376:                              # %merge2884
                                        #   in Loop: Header=BB0_374 Depth=2
	testb	%al, %al
	je	.LBB0_380
# %bb.377:                              # %loop_body2881
                                        #   in Loop: Header=BB0_374 Depth=2
	movq	(%r8), %rax
	cqto
	idivq	(%rdi)
	testq	%rdx, %rdx
	jne	.LBB0_379
# %bb.378:                              # %if_true2911
                                        #   in Loop: Header=BB0_374 Depth=2
	movq	$0, (%rsi)
	jmp	.LBB0_379
	.p2align	4, 0x90
.LBB0_380:                              # %loop_end2882
                                        #   in Loop: Header=BB0_372 Depth=1
	cmpq	$1, (%rsi)
	jne	.LBB0_382
# %bb.381:                              # %if_true2924
                                        #   in Loop: Header=BB0_372 Depth=1
	incq	(%rcx)
	jmp	.LBB0_382
.LBB0_384:                              # %loop_end2875
	cmpq	$168, (%rcx)
	jne	.LBB0_385
# %bb.383:                              # %if_true2941
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_386
.LBB0_385:                              # %if_false2942
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_386:                              # %if_merge2943
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$1, -16(%rdx)
	movq	%rsp, %rsi
	leaq	-16(%rsi), %rdx
	movq	%rdx, %rsp
	movq	$0, -16(%rsi)
	movq	%rsp, %rdi
	leaq	-16(%rdi), %rsi
	movq	%rsi, %rsp
	movq	$0, -16(%rdi)
	cmpq	$89, (%rsi)
	jg	.LBB0_389
	.p2align	4, 0x90
.LBB0_388:                              # %loop_body2957
                                        # =>This Inner Loop Header: Depth=1
	movq	(%rax), %rdi
	addq	(%rcx), %rdi
	movq	%rdi, (%rdx)
	movq	(%rcx), %rdi
	movq	%rdi, (%rax)
	movq	(%rdx), %rdi
	movq	%rdi, (%rcx)
	incq	(%rsi)
	cmpq	$89, (%rsi)
	jle	.LBB0_388
.LBB0_389:                              # %loop_end2958
	movabsq	$2880067194370816120, %rcx      # imm = 0x27F80DDAA1BA7878
	cmpq	%rcx, (%rax)
	jne	.LBB0_391
# %bb.390:                              # %if_true2978
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_392
.LBB0_391:                              # %if_false2979
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_392:                              # %if_merge2980
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$1, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$2, -16(%rdx)
	cmpq	$20, (%rcx)
	jg	.LBB0_395
	.p2align	4, 0x90
.LBB0_394:                              # %loop_body2994
                                        # =>This Inner Loop Header: Depth=1
	movq	(%rax), %rdx
	imulq	(%rcx), %rdx
	movq	%rdx, (%rax)
	incq	(%rcx)
	cmpq	$20, (%rcx)
	jle	.LBB0_394
.LBB0_395:                              # %loop_end2995
	movabsq	$2432902008176640000, %rcx      # imm = 0x21C3677C82B40000
	cmpq	%rcx, (%rax)
	jne	.LBB0_397
# %bb.396:                              # %if_true3015
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_398
.LBB0_397:                              # %if_false3016
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_398:                              # %if_merge3017
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rbx
	movq	%rbx, %rsp
	movq	$3, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %r14
	movq	%r14, %rsp
	movq	$39, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %r15
	movq	%r15, %rsp
	movq	$1, -16(%rax)
	jmp	.LBB0_399
	.p2align	4, 0x90
.LBB0_402:                              # %if_merge3048
                                        #   in Loop: Header=BB0_399 Depth=1
	movq	(%rbx), %rax
	imulq	%rax, %rax
	movq	%rax, (%rbx)
	sarq	(%r14)
.LBB0_399:                              # %loop_condition3030
                                        # =>This Inner Loop Header: Depth=1
	cmpq	$0, (%r14)
	jle	.LBB0_404
# %bb.400:                              # %loop_body3031
                                        #   in Loop: Header=BB0_399 Depth=1
	testb	$1, (%r14)
	je	.LBB0_402
# %bb.401:                              # %if_true3046
                                        #   in Loop: Header=BB0_399 Depth=1
	movq	(%r15), %rax
	imulq	(%rbx), %rax
	movq	%rax, (%r15)
	jmp	.LBB0_402
.LBB0_404:                              # %loop_end3032
	movabsq	$4052555153018976267, %rax      # imm = 0x383D9170B85FF80B
	cmpq	%rax, (%r15)
	jne	.LBB0_405
# %bb.403:                              # %if_true3069
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_406
.LBB0_405:                              # %if_false3070
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_406:                              # %if_merge3071
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rcx
	movq	%rcx, %rsp
	movq	$1000000007, -16(%rax)          # imm = 0x3B9ACA07
	movq	$2, (%rbx)
	movq	$100, (%r14)
	movq	$1, (%r15)
	jmp	.LBB0_407
	.p2align	4, 0x90
.LBB0_410:                              # %if_merge3103
                                        #   in Loop: Header=BB0_407 Depth=1
	movq	(%rbx), %rax
	imulq	%rax, %rax
	cqto
	idivq	(%rcx)
	movq	%rdx, (%rbx)
	sarq	(%r14)
.LBB0_407:                              # %loop_condition3084
                                        # =>This Inner Loop Header: Depth=1
	cmpq	$0, (%r14)
	jle	.LBB0_412
# %bb.408:                              # %loop_body3085
                                        #   in Loop: Header=BB0_407 Depth=1
	testb	$1, (%r14)
	je	.LBB0_410
# %bb.409:                              # %if_true3101
                                        #   in Loop: Header=BB0_407 Depth=1
	movq	(%r15), %rax
	imulq	(%rbx), %rax
	cqto
	idivq	(%rcx)
	movq	%rdx, (%r15)
	jmp	.LBB0_410
.LBB0_412:                              # %loop_end3086
	cmpq	$976371285, (%r15)              # imm = 0x3A323E55
	jne	.LBB0_413
# %bb.411:                              # %if_true3135
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_414
.LBB0_413:                              # %if_false3136
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_414:                              # %if_merge3137
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$1000000007, -16(%rdx)          # imm = 0x3B9ACA07
	movq	%rsp, %rsi
	leaq	-16(%rsi), %rdx
	movq	%rdx, %rsp
	movq	$1000000007, -16(%rsi)          # imm = 0x3B9ACA07
	jmp	.LBB0_415
	.p2align	4, 0x90
.LBB0_418:                              # %if_false3181
                                        #   in Loop: Header=BB0_415 Depth=1
	movq	(%rsi), %rsi
	decq	%rsi
	movq	%rsi, (%rcx)
.LBB0_415:                              # %loop_condition3150
                                        # =>This Inner Loop Header: Depth=1
	movq	(%rax), %rsi
	cmpq	(%rcx), %rsi
	jge	.LBB0_420
# %bb.416:                              # %loop_body3151
                                        #   in Loop: Header=BB0_415 Depth=1
	movq	%rsp, %rdi
	leaq	-16(%rdi), %rsi
	movq	%rsi, %rsp
	movq	(%rax), %r8
	movq	(%rcx), %r9
	leaq	(%r8,%r9), %r10
	leaq	1(%r8,%r9), %r8
	shrq	$63, %r8
	leaq	1(%r8,%r10), %r8
	sarq	%r8
	movq	%r8, -16(%rdi)
	imulq	%r8, %r8
	cmpq	(%rdx), %r8
	jg	.LBB0_418
# %bb.417:                              # %if_true3180
                                        #   in Loop: Header=BB0_415 Depth=1
	movq	(%rsi), %rsi
	movq	%rsi, (%rax)
	jmp	.LBB0_415
.LBB0_420:                              # %loop_end3152
	cmpq	$31622, (%rax)                  # imm = 0x7B86
	jne	.LBB0_421
# %bb.419:                              # %if_true3194
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_422
.LBB0_421:                              # %if_false3195
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_422:                              # %if_merge3196
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %r14
	movq	%r14, %rsp
	movq	$12345, -16(%rax)               # imm = 0x3039
	movq	%rsp, %rax
	leaq	-16(%rax), %rsi
	movq	%rsi, %rsp
	movq	$0, -16(%rax)
	movabsq	$7378697629483820647, %r8       # imm = 0x6666666666666667
	cmpq	$0, (%r14)
	jle	.LBB0_425
	.p2align	4, 0x90
.LBB0_424:                              # %loop_body3210
                                        # =>This Inner Loop Header: Depth=1
	movq	(%rsi), %rax
	leaq	(%rax,%rax,4), %rdi
	movq	(%r14), %rcx
	movq	%rcx, %rax
	imulq	%r8
	movq	%rdx, %rax
	shrq	$63, %rax
	sarq	$2, %rdx
	addq	%rax, %rdx
	addq	%rdx, %rdx
	leaq	(%rdx,%rdx,4), %rax
	subq	%rax, %rcx
	leaq	(%rcx,%rdi,2), %rax
	movq	%rax, (%rsi)
	movq	%r8, %rax
	imulq	(%r14)
	movq	%rdx, %rax
	shrq	$63, %rax
	sarq	$2, %rdx
	addq	%rax, %rdx
	movq	%rdx, (%r14)
	cmpq	$0, (%r14)
	jg	.LBB0_424
.LBB0_425:                              # %loop_end3211
	cmpq	$54321, (%rsi)                  # imm = 0xD431
	jne	.LBB0_427
# %bb.426:                              # %if_true3239
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_428
.LBB0_427:                              # %if_false3240
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_428:                              # %if_merge3241
	callq	putchar@PLT
	movq	$123456789, (%r14)              # imm = 0x75BCD15
	movq	%rsp, %rax
	leaq	-16(%rax), %rsi
	movq	%rsi, %rsp
	movq	$0, -16(%rax)
	movabsq	$7378697629483820647, %rdi      # imm = 0x6666666666666667
	cmpq	$0, (%r14)
	jle	.LBB0_431
	.p2align	4, 0x90
.LBB0_430:                              # %loop_body3255
                                        # =>This Inner Loop Header: Depth=1
	movq	(%r14), %rcx
	movq	%rcx, %rax
	imulq	%rdi
	movq	%rdx, %rax
	shrq	$63, %rax
	sarq	$2, %rdx
	addq	%rax, %rdx
	addq	%rdx, %rdx
	leaq	(%rdx,%rdx,4), %rax
	subq	%rax, %rcx
	addq	%rcx, (%rsi)
	movq	%rdi, %rax
	imulq	(%r14)
	movq	%rdx, %rax
	shrq	$63, %rax
	sarq	$2, %rdx
	addq	%rax, %rdx
	movq	%rdx, (%r14)
	cmpq	$0, (%r14)
	jg	.LBB0_430
.LBB0_431:                              # %loop_end3256
	cmpq	$45, (%rsi)
	jne	.LBB0_433
# %bb.432:                              # %if_true3281
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_434
.LBB0_433:                              # %if_false3282
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_434:                              # %if_merge3283
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$42, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rdx)
	movl	$2147495992, %edx               # imm = 0x80003038
	cmpq	$999, (%rcx)                    # imm = 0x3E7
	jg	.LBB0_437
	.p2align	4, 0x90
.LBB0_436:                              # %loop_body3297
                                        # =>This Inner Loop Header: Depth=1
	imulq	$1103515245, (%rax), %rsi       # imm = 0x41C64E6D
	leaq	12345(%rsi), %rdi
	leaq	(%rsi,%rdx), %r8
	testq	%rdi, %rdi
	cmovnsq	%rdi, %r8
	andq	$-2147483648, %r8               # imm = 0x80000000
	negq	%r8
	leaq	12345(%rsi,%r8), %rsi
	movq	%rsi, (%rax)
	incq	(%rcx)
	cmpq	$999, (%rcx)                    # imm = 0x3E7
	jle	.LBB0_436
.LBB0_437:                              # %loop_end3298
	cmpq	$1363713826, (%rax)             # imm = 0x51489F22
	jne	.LBB0_439
# %bb.438:                              # %if_true3325
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_440
.LBB0_439:                              # %if_false3326
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_440:                              # %if_merge3327
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rsi
	movq	%rsi, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %rdi
	movq	%rdi, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %r8
	movq	%r8, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %r9
	movq	%r9, %rsp
	movq	$2, -16(%rax)
	jmp	.LBB0_441
	.p2align	4, 0x90
.LBB0_450:                              # %if_merge3416
                                        #   in Loop: Header=BB0_441 Depth=1
	incq	(%r9)
.LBB0_441:                              # %loop_condition3340
                                        # =>This Loop Header: Depth=1
                                        #     Child Loop BB0_443 Depth 2
	cmpq	$9999, (%r9)                    # imm = 0x270F
	jg	.LBB0_451
# %bb.442:                              # %loop_body3341
                                        #   in Loop: Header=BB0_441 Depth=1
	movq	$1, (%rdi)
	movq	$2, (%r8)
	jmp	.LBB0_443
	.p2align	4, 0x90
.LBB0_446:                              # %if_merge3372
                                        #   in Loop: Header=BB0_443 Depth=2
	incq	(%r8)
.LBB0_443:                              # %loop_condition3347
                                        #   Parent Loop BB0_441 Depth=1
                                        # =>  This Inner Loop Header: Depth=2
	movq	(%r8), %rax
	imulq	%rax, %rax
	cmpq	(%r9), %rax
	jg	.LBB0_448
# %bb.444:                              # %loop_body3348
                                        #   in Loop: Header=BB0_443 Depth=2
	movq	(%r9), %rax
	cqto
	idivq	(%r8)
	testq	%rdx, %rdx
	jne	.LBB0_446
# %bb.445:                              # %if_true3370
                                        #   in Loop: Header=BB0_443 Depth=2
	movq	(%r8), %rax
	addq	%rax, (%rdi)
	movq	(%r8), %rax
	imulq	%rax, %rax
	cmpq	(%r9), %rax
	je	.LBB0_446
# %bb.447:                              # %if_true3389
                                        #   in Loop: Header=BB0_443 Depth=2
	movq	(%r9), %rax
	cqto
	idivq	(%r8)
	addq	%rax, (%rdi)
	incq	(%r8)
	jmp	.LBB0_443
	.p2align	4, 0x90
.LBB0_448:                              # %loop_end3349
                                        #   in Loop: Header=BB0_441 Depth=1
	movq	(%rdi), %rax
	cmpq	(%r9), %rax
	jne	.LBB0_450
# %bb.449:                              # %if_true3414
                                        #   in Loop: Header=BB0_441 Depth=1
	incq	(%rsi)
	movq	(%r9), %rax
	addq	%rax, (%rcx)
	jmp	.LBB0_450
.LBB0_451:                              # %loop_end3342
	movq	(%rsi), %rax
	cmpq	$4, %rax
	sete	%dl
	jne	.LBB0_453
# %bb.452:                              # %right3431
	xorq	$4, %rax
	movl	$8658, %edx                     # imm = 0x21D2
	xorq	(%rcx), %rdx
	orq	%rax, %rdx
	sete	%dl
.LBB0_453:                              # %merge3432
	testb	%dl, %dl
	je	.LBB0_455
# %bb.454:                              # %if_true3445
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_456
.LBB0_455:                              # %if_false3446
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_456:                              # %if_merge3447
	callq	putchar@PLT
	movl	$10, %edi
	callq	putchar@PLT
	movl	$71, %edi
	callq	putchar@PLT
	movl	$32, %edi
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rdx
	movq	%rdx, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rsi
	leaq	-16(%rsi), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rsi)
	movq	%rsp, %rdi
	leaq	-16(%rdi), %rsi
	movq	%rsi, %rsp
	movq	$-5, -16(%rdi)
	jmp	.LBB0_457
	.p2align	4, 0x90
.LBB0_459:                              # %if_true3475
                                        #   in Loop: Header=BB0_457 Depth=1
	incq	(%rdx)
	incq	(%rsi)
.LBB0_457:                              # %loop_condition3463
                                        # =>This Inner Loop Header: Depth=1
	cmpq	$5, (%rsi)
	jg	.LBB0_466
# %bb.458:                              # %loop_body3464
                                        #   in Loop: Header=BB0_457 Depth=1
	cmpq	$0, (%rsi)
	js	.LBB0_459
# %bb.460:                              # %if_false3476
                                        #   in Loop: Header=BB0_457 Depth=1
	cmpq	$0, (%rsi)
	je	.LBB0_461
# %bb.462:                              # %if_false3488
                                        #   in Loop: Header=BB0_457 Depth=1
	incq	(%rax)
	incq	(%rsi)
	jmp	.LBB0_457
	.p2align	4, 0x90
.LBB0_461:                              # %if_true3487
                                        #   in Loop: Header=BB0_457 Depth=1
	incq	(%rcx)
	incq	(%rsi)
	jmp	.LBB0_457
.LBB0_466:                              # %loop_end3465
	movq	(%rdx), %rsi
	cmpq	$5, %rsi
	sete	%dl
	jne	.LBB0_468
# %bb.467:                              # %right3505
	xorq	$5, %rsi
	movq	(%rcx), %rcx
	xorq	$1, %rcx
	orq	%rsi, %rcx
	sete	%dl
.LBB0_468:                              # %merge3506
	testb	%dl, %dl
	je	.LBB0_464
# %bb.463:                              # %right3503
	cmpq	$5, (%rax)
	sete	%al
	andb	%al, %dl
.LBB0_464:                              # %merge3504
	testb	%dl, %dl
	je	.LBB0_469
# %bb.465:                              # %if_true3526
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_470
.LBB0_469:                              # %if_false3527
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_470:                              # %if_merge3528
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rsi
	movq	%rsi, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %rdx
	movq	%rdx, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rdi
	leaq	-16(%rdi), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rdi)
	movq	%rsp, %r8
	leaq	-16(%r8), %rdi
	movq	%rdi, %rsp
	movq	$1, -16(%r8)
	movabsq	$614891469123651720, %r13       # imm = 0x888888888888888
	movabsq	$-6148914691236517205, %r8      # imm = 0xAAAAAAAAAAAAAAAB
	movabsq	$3074457345618258602, %r9       # imm = 0x2AAAAAAAAAAAAAAA
	movabsq	$6148914691236517205, %r10      # imm = 0x5555555555555555
	movabsq	$-3689348814741910323, %r11     # imm = 0xCCCCCCCCCCCCCCCD
	movabsq	$1844674407370955161, %rbx      # imm = 0x1999999999999999
	movabsq	$3689348814741910322, %r14      # imm = 0x3333333333333332
	jmp	.LBB0_471
	.p2align	4, 0x90
.LBB0_473:                              # %if_true3557
                                        #   in Loop: Header=BB0_471 Depth=1
	incq	(%rcx)
	incq	(%rdi)
.LBB0_471:                              # %loop_condition3541
                                        # =>This Inner Loop Header: Depth=1
	cmpq	$100, (%rdi)
	jg	.LBB0_484
# %bb.472:                              # %loop_body3542
                                        #   in Loop: Header=BB0_471 Depth=1
	movq	(%rdi), %r15
	movabsq	$-1229782938247303441, %r12     # imm = 0xEEEEEEEEEEEEEEEF
	imulq	%r12, %r15
	addq	%r13, %r15
	movabsq	$1229782938247303441, %r12      # imm = 0x1111111111111111
	cmpq	%r12, %r15
	jb	.LBB0_473
# %bb.474:                              # %if_false3558
                                        #   in Loop: Header=BB0_471 Depth=1
	movq	(%rdi), %r15
	imulq	%r8, %r15
	addq	%r9, %r15
	cmpq	%r10, %r15
	jb	.LBB0_475
# %bb.476:                              # %if_false3574
                                        #   in Loop: Header=BB0_471 Depth=1
	movq	(%rdi), %r15
	imulq	%r11, %r15
	addq	%rbx, %r15
	cmpq	%r14, %r15
	jbe	.LBB0_477
# %bb.478:                              # %if_false3590
                                        #   in Loop: Header=BB0_471 Depth=1
	incq	(%rax)
	incq	(%rdi)
	jmp	.LBB0_471
	.p2align	4, 0x90
.LBB0_475:                              # %if_true3573
                                        #   in Loop: Header=BB0_471 Depth=1
	incq	(%rsi)
	incq	(%rdi)
	jmp	.LBB0_471
.LBB0_477:                              # %if_true3589
                                        #   in Loop: Header=BB0_471 Depth=1
	incq	(%rdx)
	incq	(%rdi)
	jmp	.LBB0_471
.LBB0_484:                              # %loop_end3543
	movq	(%rsi), %rdi
	cmpq	$27, %rdi
	sete	%sil
	jne	.LBB0_486
# %bb.485:                              # %right3609
	xorq	$27, %rdi
	movq	(%rdx), %rdx
	xorq	$14, %rdx
	orq	%rdi, %rdx
	sete	%sil
.LBB0_486:                              # %merge3610
	testb	%sil, %sil
	je	.LBB0_483
# %bb.482:                              # %right3607
	cmpq	$6, (%rcx)
	sete	%cl
	andb	%cl, %sil
.LBB0_483:                              # %merge3608
	testb	%sil, %sil
	je	.LBB0_480
# %bb.479:                              # %right3605
	cmpq	$53, (%rax)
	sete	%al
	andb	%al, %sil
.LBB0_480:                              # %merge3606
	testb	%sil, %sil
	je	.LBB0_487
# %bb.481:                              # %if_true3637
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_488
.LBB0_487:                              # %if_false3638
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_488:                              # %if_merge3639
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rdi
	movq	%rdi, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %rsi
	movq	%rsi, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %rdx
	movq	%rdx, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %r8
	leaq	-16(%r8), %rax
	movq	%rax, %rsp
	movq	$0, -16(%r8)
	movq	%rsp, %r9
	leaq	-16(%r9), %r8
	movq	%r8, %rsp
	movq	$0, -16(%r9)
	jmp	.LBB0_489
	.p2align	4, 0x90
.LBB0_491:                              # %if_true3663
                                        #   in Loop: Header=BB0_489 Depth=1
	incq	(%rdi)
	incq	(%r8)
.LBB0_489:                              # %loop_condition3652
                                        # =>This Inner Loop Header: Depth=1
	cmpq	$100, (%r8)
	jg	.LBB0_506
# %bb.490:                              # %loop_body3653
                                        #   in Loop: Header=BB0_489 Depth=1
	cmpq	$89, (%r8)
	jg	.LBB0_491
# %bb.492:                              # %if_false3664
                                        #   in Loop: Header=BB0_489 Depth=1
	cmpq	$79, (%r8)
	jle	.LBB0_494
# %bb.493:                              # %if_true3675
                                        #   in Loop: Header=BB0_489 Depth=1
	incq	(%rsi)
	incq	(%r8)
	jmp	.LBB0_489
	.p2align	4, 0x90
.LBB0_494:                              # %if_false3676
                                        #   in Loop: Header=BB0_489 Depth=1
	cmpq	$70, (%r8)
	jl	.LBB0_496
# %bb.495:                              # %if_true3687
                                        #   in Loop: Header=BB0_489 Depth=1
	incq	(%rdx)
	incq	(%r8)
	jmp	.LBB0_489
.LBB0_496:                              # %if_false3688
                                        #   in Loop: Header=BB0_489 Depth=1
	cmpq	$60, (%r8)
	jl	.LBB0_498
# %bb.497:                              # %if_true3699
                                        #   in Loop: Header=BB0_489 Depth=1
	incq	(%rcx)
	incq	(%r8)
	jmp	.LBB0_489
.LBB0_498:                              # %if_false3700
                                        #   in Loop: Header=BB0_489 Depth=1
	incq	(%rax)
	incq	(%r8)
	jmp	.LBB0_489
.LBB0_506:                              # %loop_end3654
	movq	(%rdi), %r8
	cmpq	$11, %r8
	sete	%dil
	jne	.LBB0_508
# %bb.507:                              # %right3721
	xorq	$11, %r8
	movq	(%rsi), %rsi
	xorq	$10, %rsi
	orq	%r8, %rsi
	sete	%dil
.LBB0_508:                              # %merge3722
	testb	%dil, %dil
	je	.LBB0_505
# %bb.504:                              # %right3719
	cmpq	$10, (%rdx)
	sete	%dl
	andb	%dl, %dil
.LBB0_505:                              # %merge3720
	testb	%dil, %dil
	je	.LBB0_503
# %bb.502:                              # %right3717
	cmpq	$10, (%rcx)
	sete	%cl
	andb	%cl, %dil
.LBB0_503:                              # %merge3718
	testb	%dil, %dil
	je	.LBB0_500
# %bb.499:                              # %right3715
	cmpq	$60, (%rax)
	sete	%al
	andb	%al, %dil
.LBB0_500:                              # %merge3716
	testb	%dil, %dil
	je	.LBB0_509
# %bb.501:                              # %if_true3756
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_510
.LBB0_509:                              # %if_false3757
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_510:                              # %if_merge3758
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rsp
	movq	$5, -16(%rax)
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_512
# %bb.511:                              # %if_true3835
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_513
.LBB0_512:                              # %if_false3836
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_513:                              # %if_merge3837
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$7, -16(%rdx)
	movb	$1, %dl
	testb	%dl, %dl
	jne	.LBB0_518
# %bb.514:                              # %if_true3854
	movq	$1, (%rax)
	jmp	.LBB0_515
.LBB0_518:                              # %if_false3855
	cmpq	$2, (%rcx)
	jne	.LBB0_519
# %bb.517:                              # %if_true3862
	movq	$2, (%rax)
	jmp	.LBB0_515
.LBB0_519:                              # %if_false3863
	cmpq	$3, (%rcx)
	jne	.LBB0_515
# %bb.520:                              # %if_true3870
	movq	$3, (%rax)
.LBB0_515:                              # %if_merge3856
	cmpq	$0, (%rax)
	je	.LBB0_516
# %bb.521:                              # %if_false3878
	incq	-56(%rbp)
	movl	$70, %edi
	jmp	.LBB0_522
.LBB0_516:                              # %if_true3877
	incq	-48(%rbp)
	movl	$46, %edi
.LBB0_522:                              # %if_merge3879
	callq	putchar@PLT
	movq	%rsp, %rdi
	leaq	-16(%rdi), %rax
	movq	%rax, %rsp
	movq	$17, -16(%rdi)
	movq	%rsp, %r8
	leaq	-16(%r8), %rcx
	movq	%rcx, %rsp
	movq	$42, -16(%r8)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rsi
	movq	%rsi, %rsp
	movq	$29, -16(%rdx)
	movq	%rsp, %r9
	leaq	-16(%r9), %rdx
	movq	%rdx, %rsp
	movq	$0, -16(%r9)
	movq	-16(%r8), %r8
	cmpq	%r8, -16(%rdi)
	setge	%dil
	jl	.LBB0_524
# %bb.523:                              # %right3892
	setge	%r8b
	movq	(%rax), %rdi
	cmpq	(%rsi), %rdi
	setge	%dil
	andb	%r8b, %dil
.LBB0_524:                              # %merge3893
	testb	%dil, %dil
	je	.LBB0_529
# %bb.525:                              # %if_true3905
	movq	(%rax), %rax
	jmp	.LBB0_526
.LBB0_529:                              # %if_false3906
	movq	(%rcx), %rax
	cmpq	(%rsi), %rax
	jl	.LBB0_530
# %bb.528:                              # %if_true3915
	movq	(%rcx), %rax
	jmp	.LBB0_526
.LBB0_530:                              # %if_false3916
	movq	(%rsi), %rax
.LBB0_526:                              # %if_merge3907
	movq	%rax, (%rdx)
	cmpq	$42, (%rdx)
	jne	.LBB0_531
# %bb.527:                              # %if_true3924
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_532
.LBB0_531:                              # %if_false3925
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_532:                              # %if_merge3926
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rsp
	movq	$0, -16(%rax)
	xorl	%eax, %eax
	testb	%al, %al
	je	.LBB0_533
# %bb.534:                              # %if_false3956
	incq	-56(%rbp)
	movl	$70, %edi
	jmp	.LBB0_535
.LBB0_533:                              # %if_true3955
	incq	-48(%rbp)
	movl	$46, %edi
.LBB0_535:                              # %if_merge3957
	callq	putchar@PLT
	movl	$10, %edi
	callq	putchar@PLT
	movl	$72, %edi
	callq	putchar@PLT
	movl	$32, %edi
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %r13
	movq	%r13, %rsp
	movq	$1, -16(%rax)
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rsp
	movq	$3, -16(%rcx)
	cmpq	$1, -16(%rax)
	jne	.LBB0_537
# %bb.536:                              # %if_true3981
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_538
.LBB0_537:                              # %if_false3982
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_538:                              # %if_merge3983
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rsp
	movq	(%r13), %rcx
	addq	$10, %rcx
	movq	%rcx, -16(%rax)
	cmpq	$11, %rcx
	jne	.LBB0_540
# %bb.539:                              # %if_true4005
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_541
.LBB0_540:                              # %if_false4006
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_541:                              # %if_merge4007
	callq	putchar@PLT
	movq	$42, (%r13)
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_543
# %bb.542:                              # %if_true4025
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_544
.LBB0_543:                              # %if_false4026
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_544:                              # %if_merge4027
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %r14
	movq	%r14, %rsp
	movq	$0, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rbx
	movq	%rbx, %rsp
	movq	$0, -16(%rdx)
	movq	%rsp, %rsi
	leaq	-16(%rsi), %rax
	movq	%rax, %rsp
	movq	$7, -16(%rsi)
	movq	$7, -16(%rdx)
	movq	$7, -16(%rcx)
	movb	$1, %cl
	testb	%cl, %cl
	jne	.LBB0_545
# %bb.546:                              # %merge4043
	testb	%cl, %cl
	jne	.LBB0_547
.LBB0_548:                              # %merge4041
	testb	%cl, %cl
	je	.LBB0_550
.LBB0_549:                              # %if_true4060
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_551
.LBB0_545:                              # %right4042
	movl	$7, %ecx
	xorq	$7, %rcx
	movq	(%rbx), %rdx
	xorq	$7, %rdx
	orq	%rcx, %rdx
	sete	%cl
	testb	%cl, %cl
	je	.LBB0_548
.LBB0_547:                              # %right4040
	cmpq	$7, (%rax)
	sete	%al
	andb	%al, %cl
	testb	%cl, %cl
	jne	.LBB0_549
.LBB0_550:                              # %if_false4061
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_551:                              # %if_merge4062
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rsp
	movq	$3, (%r14)
	movq	$4, (%rbx)
	movq	$7, -16(%rax)
	movb	$1, %al
	testb	%al, %al
	jne	.LBB0_552
# %bb.553:                              # %merge4081
	testb	%al, %al
	jne	.LBB0_554
.LBB0_555:                              # %merge4079
	testb	%al, %al
	je	.LBB0_557
.LBB0_556:                              # %if_true4100
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_558
.LBB0_552:                              # %right4080
	movl	$7, %eax
	xorq	$7, %rax
	movq	(%r14), %rcx
	xorq	$3, %rcx
	orq	%rax, %rcx
	sete	%al
	testb	%al, %al
	je	.LBB0_555
.LBB0_554:                              # %right4078
	cmpq	$4, (%rbx)
	sete	%cl
	andb	%cl, %al
	testb	%al, %al
	jne	.LBB0_556
.LBB0_557:                              # %if_false4101
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_558:                              # %if_merge4102
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rsp
	movq	$99, -16(%rax)
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_560
# %bb.559:                              # %if_true4119
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_561
.LBB0_560:                              # %if_false4120
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_561:                              # %if_merge4121
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$5, -16(%rcx)
	movq	%rsp, %rdx
	leaq	-16(%rdx), %rcx
	movq	%rcx, %rsp
	movq	$0, -16(%rdx)
	.p2align	4, 0x90
.LBB0_562:                              # %loop_condition4134
                                        # =>This Inner Loop Header: Depth=1
	movq	(%rax), %rdx
	decq	%rdx
	movq	%rdx, (%rax)
	testq	%rdx, %rdx
	jle	.LBB0_564
# %bb.563:                              # %loop_body4135
                                        #   in Loop: Header=BB0_562 Depth=1
	incq	(%rcx)
	jmp	.LBB0_562
.LBB0_564:                              # %loop_end4136
	movq	(%rcx), %rcx
	cmpq	$4, %rcx
	sete	%dl
	jne	.LBB0_566
# %bb.565:                              # %right4149
	xorq	$4, %rcx
	orq	(%rax), %rcx
	sete	%dl
.LBB0_566:                              # %merge4150
	testb	%dl, %dl
	je	.LBB0_568
# %bb.567:                              # %if_true4163
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_569
.LBB0_568:                              # %if_false4164
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_569:                              # %if_merge4165
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %rsp
	movq	$1, -16(%rax)
	incq	(%r13)
	movq	%rsp, %rax
	leaq	-16(%rax), %rsp
	movq	$2, -16(%rax)
	movq	(%r13), %rax
	addq	$2, %rax
	movq	%rax, (%r13)
	cmpq	$45, %rax
	jne	.LBB0_571
# %bb.570:                              # %if_true4193
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_572
.LBB0_571:                              # %if_false4194
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_572:                              # %if_merge4195
	callq	putchar@PLT
	movq	%rsp, %rcx
	leaq	-16(%rcx), %rax
	movq	%rax, %rsp
	movq	$0, -16(%rcx)
	cmpq	$2, (%rax)
	jg	.LBB0_575
	.p2align	4, 0x90
.LBB0_574:                              # %loop_body4209
                                        # =>This Inner Loop Header: Depth=1
	incq	(%rax)
	cmpq	$2, (%rax)
	jle	.LBB0_574
.LBB0_575:                              # %loop_end4210
	movq	%rsp, %rax
	leaq	-16(%rax), %rsp
	movq	$77, -16(%rax)
	xorl	%eax, %eax
	testb	%al, %al
	jne	.LBB0_577
# %bb.576:                              # %if_true4224
	incq	-48(%rbp)
	movl	$46, %edi
	jmp	.LBB0_578
.LBB0_577:                              # %if_false4225
	incq	-56(%rbp)
	movl	$70, %edi
.LBB0_578:                              # %if_merge4226
	callq	putchar@PLT
	movl	$10, %edi
	callq	putchar@PLT
	movq	%rsp, %rax
	leaq	-16(%rax), %r13
	movq	%r13, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %r14
	movq	%r14, %rsp
	movq	$1, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %r15
	movq	%r15, %rsp
	movq	$0, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %r12
	movq	%r12, %rsp
	movq	$1, -16(%rax)
	movq	%rsp, %rax
	leaq	-16(%rax), %rbx
	movq	%rbx, %rsp
	movq	$1, -16(%rax)
	jmp	.LBB0_579
	.p2align	4, 0x90
.LBB0_587:                              # %if_merge4263
                                        #   in Loop: Header=BB0_579 Depth=1
	incq	(%rbx)
.LBB0_579:                              # %loop_condition4240
                                        # =>This Loop Header: Depth=1
                                        #     Child Loop BB0_582 Depth 2
                                        #     Child Loop BB0_584 Depth 2
	cmpq	$90, (%rbx)
	jg	.LBB0_588
# %bb.580:                              # %loop_body4241
                                        #   in Loop: Header=BB0_579 Depth=1
	movq	(%r13), %rax
	addq	(%r14), %rax
	movq	%rax, (%r15)
	movq	(%r14), %rax
	movq	%rax, (%r13)
	movq	(%r15), %rax
	movq	%rax, (%r14)
	movq	(%rbx), %rax
	movabsq	$-1229782938247303441, %rcx     # imm = 0xEEEEEEEEEEEEEEEF
	imulq	%rcx, %rax
	movabsq	$614891469123651720, %rcx       # imm = 0x888888888888888
	addq	%rcx, %rax
	movabsq	$1229782938247303441, %rcx      # imm = 0x1111111111111111
	cmpq	%rcx, %rax
	jae	.LBB0_587
# %bb.581:                              # %if_true4261
                                        #   in Loop: Header=BB0_579 Depth=1
	movq	$1, (%r12)
	movabsq	$7378697629483820647, %rcx      # imm = 0x6666666666666667
	.p2align	4, 0x90
.LBB0_582:                              # %loop_condition4264
                                        #   Parent Loop BB0_579 Depth=1
                                        # =>  This Inner Loop Header: Depth=2
	movq	%rcx, %rax
	imulq	(%r13)
	movq	%rdx, %rax
	shrq	$63, %rax
	sarq	$2, %rdx
	addq	%rax, %rdx
	cmpq	%rdx, (%r12)
	jg	.LBB0_584
# %bb.583:                              # %loop_body4265
                                        #   in Loop: Header=BB0_582 Depth=2
	movq	(%r12), %rax
	addq	%rax, %rax
	leaq	(%rax,%rax,4), %rax
	movq	%rax, (%r12)
	jmp	.LBB0_582
	.p2align	4, 0x90
.LBB0_585:                              # %loop_body4282
                                        #   in Loop: Header=BB0_584 Depth=2
	movq	(%r13), %rax
	cqto
	idivq	(%r12)
	movq	%rax, %rdi
	imulq	%rcx
	movq	%rdx, %rax
	shrq	$63, %rax
	shrq	$2, %rdx
	addl	%eax, %edx
	addl	%edx, %edx
	leal	(%rdx,%rdx,4), %eax
	subl	%eax, %edi
	addl	$48, %edi
                                        # kill: def $edi killed $edi killed $rdi
	callq	putchar@PLT
	movabsq	$7378697629483820647, %rcx      # imm = 0x6666666666666667
	movq	%rcx, %rax
	imulq	(%r12)
	movq	%rdx, %rax
	shrq	$63, %rax
	sarq	$2, %rdx
	addq	%rax, %rdx
	movq	%rdx, (%r12)
.LBB0_584:                              # %loop_condition4281
                                        #   Parent Loop BB0_579 Depth=1
                                        # =>  This Inner Loop Header: Depth=2
	cmpq	$0, (%r12)
	jg	.LBB0_585
# %bb.586:                              # %loop_end4283
                                        #   in Loop: Header=BB0_579 Depth=1
	movl	$10, %edi
	callq	putchar@PLT
	jmp	.LBB0_587
.LBB0_588:                              # %loop_end4242
	movq	%rsp, %rax
	leaq	-16(%rax), %rbx
	movq	%rbx, %rsp
	movq	$1, -16(%rax)
	jmp	.LBB0_589
	.p2align	4, 0x90
.LBB0_596:                              # %loop_end4338
                                        #   in Loop: Header=BB0_589 Depth=1
	movl	$10, %edi
	callq	putchar@PLT
	incq	(%rbx)
.LBB0_589:                              # %loop_condition4315
                                        # =>This Loop Header: Depth=1
                                        #     Child Loop BB0_592 Depth 2
                                        #     Child Loop BB0_594 Depth 2
	cmpq	$5, (%rbx)
	jg	.LBB0_597
# %bb.590:                              # %loop_body4316
                                        #   in Loop: Header=BB0_589 Depth=1
	movq	%rsp, %rax
	leaq	-16(%rax), %r14
	movq	%r14, %rsp
	movq	(%rbx), %rcx
	movq	%rcx, -16(%rax)
	cmpq	$4, (%r14)
	jg	.LBB0_593
	.p2align	4, 0x90
.LBB0_592:                              # %loop_body4324
                                        #   Parent Loop BB0_589 Depth=1
                                        # =>  This Inner Loop Header: Depth=2
	movl	$32, %edi
	callq	putchar@PLT
	incq	(%r14)
	cmpq	$4, (%r14)
	jle	.LBB0_592
.LBB0_593:                              # %loop_end4325
                                        #   in Loop: Header=BB0_589 Depth=1
	movq	%rsp, %rax
	leaq	-16(%rax), %r14
	movq	%r14, %rsp
	movq	$0, -16(%rax)
	.p2align	4, 0x90
.LBB0_594:                              # %loop_condition4336
                                        #   Parent Loop BB0_589 Depth=1
                                        # =>  This Inner Loop Header: Depth=2
	movq	(%rbx), %rax
	leaq	-1(%rax,%rax), %rax
	cmpq	%rax, (%r14)
	jge	.LBB0_596
# %bb.595:                              # %loop_body4337
                                        #   in Loop: Header=BB0_594 Depth=2
	movl	$42, %edi
	callq	putchar@PLT
	incq	(%r14)
	jmp	.LBB0_594
.LBB0_597:                              # %loop_end4317
	movq	%rsp, %rax
	leaq	-16(%rax), %r14
	movq	%r14, %rsp
	movq	$1, -16(%rax)
	movabsq	$7378697629483820647, %rbx      # imm = 0x6666666666666667
	.p2align	4, 0x90
.LBB0_598:                              # %loop_condition4364
                                        # =>This Inner Loop Header: Depth=1
	movq	%rbx, %rax
	imulq	-48(%rbp)
	movq	%rdx, %rax
	shrq	$63, %rax
	sarq	$2, %rdx
	addq	%rax, %rdx
	cmpq	%rdx, (%r14)
	jg	.LBB0_600
# %bb.599:                              # %loop_body4365
                                        #   in Loop: Header=BB0_598 Depth=1
	movq	(%r14), %rax
	addq	%rax, %rax
	leaq	(%rax,%rax,4), %rax
	movq	%rax, (%r14)
	jmp	.LBB0_598
	.p2align	4, 0x90
.LBB0_601:                              # %loop_body4382
                                        #   in Loop: Header=BB0_600 Depth=1
	movq	-48(%rbp), %rax
	cqto
	idivq	(%r14)
	movq	%rax, %rdi
	imulq	%rbx
	movq	%rdx, %rax
	shrq	$63, %rax
	shrq	$2, %rdx
	addl	%eax, %edx
	addl	%edx, %edx
	leal	(%rdx,%rdx,4), %eax
	subl	%eax, %edi
	addl	$48, %edi
                                        # kill: def $edi killed $edi killed $rdi
	callq	putchar@PLT
	movq	%rbx, %rax
	imulq	(%r14)
	movq	%rdx, %rax
	shrq	$63, %rax
	sarq	$2, %rdx
	addq	%rax, %rdx
	movq	%rdx, (%r14)
.LBB0_600:                              # %loop_condition4381
                                        # =>This Inner Loop Header: Depth=1
	cmpq	$0, (%r14)
	jg	.LBB0_601
# %bb.602:                              # %loop_end4383
	movl	$32, %edi
	callq	putchar@PLT
	movl	$112, %edi
	callq	putchar@PLT
	movl	$97, %edi
	callq	putchar@PLT
	movl	$115, %edi
	callq	putchar@PLT
	movl	$115, %edi
	callq	putchar@PLT
	movl	$10, %edi
	callq	putchar@PLT
	movq	$1, (%r14)
	movabsq	$7378697629483820647, %rbx      # imm = 0x6666666666666667
	.p2align	4, 0x90
.LBB0_603:                              # %loop_condition4416
                                        # =>This Inner Loop Header: Depth=1
	movq	%rbx, %rax
	imulq	-56(%rbp)
	movq	%rdx, %rax
	shrq	$63, %rax
	sarq	$2, %rdx
	addq	%rax, %rdx
	cmpq	%rdx, (%r14)
	jg	.LBB0_605
# %bb.604:                              # %loop_body4417
                                        #   in Loop: Header=BB0_603 Depth=1
	movq	(%r14), %rax
	addq	%rax, %rax
	leaq	(%rax,%rax,4), %rax
	movq	%rax, (%r14)
	jmp	.LBB0_603
	.p2align	4, 0x90
.LBB0_606:                              # %loop_body4435
                                        #   in Loop: Header=BB0_605 Depth=1
	movq	-56(%rbp), %rax
	cqto
	idivq	(%r14)
	movq	%rax, %rdi
	imulq	%rbx
	movq	%rdx, %rax
	shrq	$63, %rax
	shrq	$2, %rdx
	addl	%eax, %edx
	addl	%edx, %edx
	leal	(%rdx,%rdx,4), %eax
	subl	%eax, %edi
	addl	$48, %edi
                                        # kill: def $edi killed $edi killed $rdi
	callq	putchar@PLT
	movq	%rbx, %rax
	imulq	(%r14)
	movq	%rdx, %rax
	shrq	$63, %rax
	sarq	$2, %rdx
	addq	%rax, %rdx
	movq	%rdx, (%r14)
.LBB0_605:                              # %loop_condition4434
                                        # =>This Inner Loop Header: Depth=1
	cmpq	$0, (%r14)
	jg	.LBB0_606
# %bb.607:                              # %loop_end4436
	movl	$32, %edi
	callq	putchar@PLT
	movl	$102, %edi
	callq	putchar@PLT
	movl	$97, %edi
	callq	putchar@PLT
	movl	$105, %edi
	callq	putchar@PLT
	movl	$108, %edi
	callq	putchar@PLT
	movl	$10, %edi
	callq	putchar@PLT
	cmpq	$0, -56(%rbp)
	je	.LBB0_608
# %bb.609:                              # %if_false4475
	movl	$70, %edi
	callq	putchar@PLT
	movl	$65, %edi
	callq	putchar@PLT
	movl	$73, %edi
	callq	putchar@PLT
	movl	$76, %edi
	jmp	.LBB0_610
.LBB0_608:                              # %if_true4474
	movl	$79, %edi
	callq	putchar@PLT
	movl	$75, %edi
.LBB0_610:                              # %if_merge4476
	callq	putchar@PLT
	movl	$10, %edi
	callq	putchar@PLT
	leaq	-40(%rbp), %rsp
	popq	%rbx
	popq	%r12
	popq	%r13
	popq	%r14
	popq	%r15
	popq	%rbp
	.cfi_def_cfa %rsp, 8
	retq
.Lfunc_end0:
	.size	main, .Lfunc_end0-main
	.cfi_endproc
                                        # -- End function
	.section	".note.GNU-stack","",@progbits
