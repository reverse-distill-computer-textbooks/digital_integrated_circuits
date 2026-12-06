`timescale 1ns/1ps
module carry_save_tb;
    reg [3:0] a,b,c;
    wire [3:0] sum;
    wire [4:0] carry;
    reg [5:0] expected, actual;
    carry_save #(.W(4)) dut(a,b,c,sum,carry);
    initial begin
        for (int i=0; i<16; i++)
            for (int j=0; j<16; j++)
                for (int k=0; k<16; k++) begin
                    a=i[3:0]; b=j[3:0]; c=k[3:0];
                    #1;
                    expected={2'b0,a}+{2'b0,b}+{2'b0,c};
                    actual={2'b0,sum}+{1'b0,carry};
                    if (actual !== expected || carry[0] !== 0)
                        $fatal(1,"unexpected compression of %0d + %0d + %0d",i,j,k);
                end
        $display("PASS: all 4096 four-bit triples and carry alignment");
        $finish;
    end
endmodule
