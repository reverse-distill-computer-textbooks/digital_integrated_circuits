# Digital Integrated Circuits: A Design Perspective: Study Notes

Original study companion to Jan M. Rabaey, [1996, first edition](https://www.janrabaey.com/digital-ics). Tracks the 11 verified chapters of the first edition (Prentice Hall, ISBN 0-13-178609-1). In-chapter headings are original topic groupings; the full numbered subsection list was not independently verified. The 2003 revision has different chapter numbering and authorship. Circuit abstractions here do not replace transistor models, extracted timing, or silicon measurements.

- [Run the Python and Rust labs](examples/README.md).
- [SystemVerilog carry-save compressor and testbench](examples/rtl/README.md).
- For the searchable reader, run `python3 -m http.server 8000` from this directory and open [localhost:8000](http://localhost:8000/).
- To navigate in GitHub, use the same chapter index below.

Each chapter identifies the assumptions behind its main techniques and gives an original check or exercise. Use the two languages to compare observable results, not to infer correctness simply from agreement.

## Chapters

- [1. Introduction](chapters/01-introduction.md)
- [2. The Devices](chapters/02-devices.md)
- [3. The Inverter](chapters/03-inverter.md)
- [4. Designing Combinational Logic Gates in CMOS](chapters/04-combinational.md)
- [5. Very High Performance Digital Circuits](chapters/05-high-performance.md)
- [6. Designing Sequential Logic Circuits](chapters/06-sequential.md)
- [7. Designing Arithmetic Building Blocks](chapters/07-arithmetic.md)
- [8. Coping with Interconnect](chapters/08-interconnect.md)
- [9. Timing Issues in Digital Circuits](chapters/09-timing.md)
- [10. Designing Memory and Array Structures](chapters/10-memory.md)
- [11. Design Methodologies](chapters/11-methodology.md)

The notes and toy examples are original. The [MIT license](LICENSE) applies only to this repository's original materials.
