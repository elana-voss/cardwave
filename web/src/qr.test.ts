// qr.ts: a fixed address's code, module by module, with its margin, its colours and its name.
import { expect, test } from "vitest";
import { qrCode } from "./qr";

/** The code of "http://192.168.1.20:8477/" (version 2, 25 modules), a row a line, "#" the dark ones. */
const EXPECTED = `#######....##.#...#######
#.....#...####.#..#.....#
#.###.#.#.###...#.#.###.#
#.###.#.##..##....#.###.#
#.###.#.####..#...#.###.#
#.....#.#..##..##.#.....#
#######.#.#.#.#.#.#######
........#.#....#.........
#.#####...####.##.#####..
#.###....#..###..#.....#.
#.#####..##..#.#..##.#.##
###.##.##...#...#...#...#
#....###.#.###....###.###
##.#.#.##.#..##......#.#.
#.#.#.#.##.##..#.#.#.#.##
#.#.....#..#...#.....#..#
#...#.###..###..#####.#..
........###.#.#.#...###..
#######..##...#.#.#.#####
#.....#.####...##...##.##
#.###.#.#..###.########..
#.###.#.#.###.###.###.###
#.###.#.###..##..#....#.#
#.....#..#.#..#.#.####..#
#######.#.#..#.#.########`;

test("an address's code stands dark on white with a margin of four modules, and is named", () => {
  const svg = qrCode("http://192.168.1.20:8477/", "QR code for it");
  expect([svg.getAttribute("role"), svg.getAttribute("aria-label")]).toEqual(["img", "QR code for it"]);
  expect(svg.getAttribute("viewBox")).toBe("0 0 33 33");
  const [light, dark] = [svg.querySelector("rect")!, svg.querySelector("path")!];
  expect([light.getAttribute("fill"), dark.getAttribute("fill")]).toEqual(["#fff", "#000"]);

  const rows = Array.from({ length: 33 }, () => Array<string>(33).fill("."));
  for (const [, x, y] of dark.getAttribute("d")!.matchAll(/M(\d+) (\d+)h1v1h-1z/g)) rows[Number(y)]![Number(x)] = "#";
  const margin = rows.filter((row, y) => row.some((cell, x) => cell === "#" && (x < 4 || x > 28 || y < 4 || y > 28)));
  expect(margin).toEqual([]);
  expect(rows.slice(4, 29).map((row) => row.slice(4, 29).join("")).join("\n")).toBe(EXPECTED);
});
