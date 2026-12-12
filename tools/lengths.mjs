// The named functions of TypeScript and JavaScript files, for tools/lengths.py: reads a JSON list of paths on stdin,
// writes a JSON list of [path, name, first line, lines]. A named function is a declaration, a method, an accessor,
// a constructor, or a function or arrow bound to a variable, a class or object property, assigned (`a.b = () => …`,
// named `a.b`) or the default export (`default`); a callback handed to a call is not.
// It parses with the `typescript` package web/ already has (web/node_modules), no package of its own.
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const ts = createRequire(new URL("../web/package.json", import.meta.url))("typescript");
const paths = JSON.parse(readFileSync(0, "utf8"));
const out = [];
for (const path of paths) {
  const source = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
  const line = (pos) => source.getLineAndCharacterOfPosition(pos).line + 1;
  const visit = (node) => {
    const named = namedFunction(node);
    if (named) out.push([path, named.name, line(named.node.getStart()), line(named.node.end) - line(named.node.getStart()) + 1]);
    ts.forEachChild(node, visit);
  };
  visit(source);
}
process.stdout.write(JSON.stringify(out));

/** The node and its name when `node` is a named function, else undefined. */
function namedFunction(node) {
  const isFunction = (n) => n && (ts.isArrowFunction(n) || ts.isFunctionExpression(n));
  if ((ts.isFunctionDeclaration(node) || ts.isMethodDeclaration(node) || ts.isGetAccessor(node) || ts.isSetAccessor(node)) && node.body)
    return { node, name: node.name?.getText() ?? "default" };
  if (ts.isConstructorDeclaration(node) && node.body) return { node, name: "constructor" };
  if ((ts.isVariableDeclaration(node) || ts.isPropertyDeclaration(node) || ts.isPropertyAssignment(node)) && isFunction(node.initializer))
    return { node, name: node.name.getText() };
  if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.EqualsToken && isFunction(node.right)) return { node, name: node.left.getText() };
  if (ts.isExportAssignment(node) && isFunction(node.expression)) return { node, name: "default" };
  return undefined;
}
