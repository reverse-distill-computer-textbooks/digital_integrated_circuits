`timescale 1ns/1ps
// Reduce three W-bit unsigned operands to two vectors of equal total value.
module carry_save #(parameter integer W = 4)(
    input  wire [W-1:0] a,b,c,
    output wire [W-1:0] sum,
    output wire [W:0]   carry
);
    assign sum = a ^ b ^ c;
    assign carry = {((a & b) | (a & c) | (b & c)), 1'b0};
endmodule
