// Single-digit decimal adder via UART.
// Type two digits (0-9) and see A+B=sum (e.g. 3+5=8).

(LOOP)
    // Read first digit
(WAIT1)
    @UART_STATUS
    D=M
    @1
    D=D&A
    @WAIT1
    D;JEQ
    @KBD
    D=M
    @R0
    M=D

    // Echo it
    @R9
    M=D
    @RET_ECHO1
    D=A
    @R14
    M=D
    @SEND_CHAR
    0;JMP
(RET_ECHO1)

    // Send '+'
    @43
    D=A
    @R9
    M=D
    @RET_PLUS
    D=A
    @R14
    M=D
    @SEND_CHAR
    0;JMP
(RET_PLUS)

    // Read second digit
(WAIT2)
    @UART_STATUS
    D=M
    @1
    D=D&A
    @WAIT2
    D;JEQ
    @KBD
    D=M
    @R1
    M=D

    // Echo it
    @R9
    M=D
    @RET_ECHO2
    D=A
    @R14
    M=D
    @SEND_CHAR
    0;JMP
(RET_ECHO2)

    // Send '='
    @61
    D=A
    @R9
    M=D
    @RET_EQ
    D=A
    @R14
    M=D
    @SEND_CHAR
    0;JMP
(RET_EQ)

    // Compute sum: (R0 - 48) + (R1 - 48)
    @R0
    D=M
    @48
    D=D-A
    @R2
    M=D
    @R1
    D=M
    @48
    D=D-A
    @R2
    D=D+M
    @R6
    M=D

    // Output sum as decimal (0-18)
    @R6
    D=M
    @10
    D=D-A
    @SINGLE_DIGIT
    D;JLT

    // Sum >= 10: output '1', then remainder
    @R6
    D=M
    @10
    D=D-A
    @R6
    M=D
    @49
    D=A
    @R9
    M=D
    @RET_TENS
    D=A
    @R14
    M=D
    @SEND_CHAR
    0;JMP
(RET_TENS)

(SINGLE_DIGIT)
    // Output ones digit
    @R6
    D=M
    @48
    D=D+A
    @R9
    M=D
    @RET_ONES
    D=A
    @R14
    M=D
    @SEND_CHAR
    0;JMP
(RET_ONES)

    // Send CR
    @13
    D=A
    @R9
    M=D
    @RET_CR
    D=A
    @R14
    M=D
    @SEND_CHAR
    0;JMP
(RET_CR)

    // Send LF
    @10
    D=A
    @R9
    M=D
    @RET_LF
    D=A
    @R14
    M=D
    @SEND_CHAR
    0;JMP
(RET_LF)

    @LOOP
    0;JMP

// Sends the ASCII char in R9, returns via R14.
(SEND_CHAR)
(WAIT_TX_READY)
    @UART_STATUS
    D=M
    @2
    D=D&A
    @WAIT_TX_READY
    D;JEQ
    @R9
    D=M
    @UART_TX
    M=D
    @R14
    A=M
    0;JMP
