// Enumerate public symbols from the pinned entry points using TypeScript's own resolver.
import { createRequire } from 'node:module';
import { writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { loadUpstream } from './load-upstream.mjs';
const {root,revision} = await loadUpstream(process.argv[2],process.argv[3]);
const tools = dirname(fileURLToPath(import.meta.url));
const require = createRequire(pathToFileURL(join(process.argv[3] ? resolve(process.argv[3]) : tools,'inventory.cjs')));
const ts = require('typescript');
const packages = ['motion-utils','motion-dom','framer-motion'];
const entries = packages.map(name=>join(root,'packages',name,'src/index.ts'));
const program = ts.createProgram(entries,{
    target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,
    moduleResolution:ts.ModuleResolutionKind.Bundler,skipLibCheck:true,
    paths:Object.fromEntries(packages.map(name=>[name,[join(root,'packages',name,'src/index.ts')]])),
});
const checker = program.getTypeChecker();
const inventory = {
    repository:'https://github.com/motiondivision/motion',revision,
    note:'Complete entry-point symbol inventory, not a claim of Rust/native feature parity. React/DOM/WAAPI exports require native counterparts.',
    packages:{},
};
for (let i=0;i<packages.length;i++) {
    const file = program.getSourceFile(entries[i]);
    const module = checker.getSymbolAtLocation(file);
    if (!module) throw Error('could not resolve '+entries[i]);
    const exports = checker.getExportsOfModule(module).map(symbol=>{
        const target = symbol.flags & ts.SymbolFlags.Alias ? checker.getAliasedSymbol(symbol) : symbol;
        const value = !!(target.flags & ts.SymbolFlags.Value);
        const type = !!(target.flags & ts.SymbolFlags.Type);
        return {
            name:symbol.getName(),kind:value ? (type?'value-and-type':'value') : (type?'type':'unknown'),
            declarations:(target.declarations || symbol.declarations || []).map(declaration=>{
                const source = declaration.getSourceFile();
                return {path:relative(root,source.fileName).replaceAll('\\','/'),line:source.getLineAndCharacterOfPosition(declaration.getStart(source)).line+1};
            }),
        };
    }).sort((a,b)=>a.name < b.name ? -1 : a.name > b.name ? 1 : 0);
    if (exports.length < 20) throw Error('unexpectedly incomplete entry point '+packages[i]);
    inventory.packages[packages[i]] = exports;
}
writeFileSync(process.argv[4] || join(tools,'../docs/upstream-exports.json'),JSON.stringify(inventory,null,2)+'\n');
process.stdout.write(JSON.stringify({revision,exports:Object.fromEntries(Object.entries(inventory.packages).map(([name,exports])=>[name,exports.length]))})+'\n');
