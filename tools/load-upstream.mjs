// Execute unmodified TypeScript at one pinned commit; all reference tools share this loader.
import { registerHooks, createRequire } from 'node:module';
import { readFileSync, existsSync } from 'node:fs';
import { resolve, dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { execFileSync } from 'node:child_process';

export async function loadUpstream(checkout, typescriptPrefix) {
  const root = resolve(checkout);
  const revision = execFileSync('git', ['-C', root, 'rev-parse', 'HEAD'], {encoding:'utf8'}).trim();
  if (revision !== '3a1eeca4692d5a01db86f70f6647af60816ec846') throw Error('wrong Motion revision');
  const require = createRequire(pathToFileURL(join(typescriptPrefix ? resolve(typescriptPrefix) : dirname(fileURLToPath(import.meta.url)), 'loader.cjs')));
  const ts = require('typescript');
  process.env.NODE_ENV = 'production';
  registerHooks({
    resolve(specifier, context, next) {
      let path;
      if (specifier === 'motion-utils') path = join(root,'packages/motion-utils/src/index.ts');
      else if (specifier === 'motion-dom') path = join(root,'packages/motion-dom/src/index.ts');
      else if (specifier.startsWith('.') && context.parentURL?.startsWith('file:')) {
        const base = fileURLToPath(new URL(specifier,context.parentURL));
        path = [base,base+'.ts',join(base,'index.ts')].find(p => existsSync(p) && p.endsWith('.ts'));
      }
      return path ? {url:pathToFileURL(path).href,shortCircuit:true} : next(specifier,context);
    },
    load(url,context,next) {
      if (!url.endsWith('.ts')) return next(url,context);
      return {format:'module',shortCircuit:true,source:ts.transpileModule(readFileSync(fileURLToPath(url),'utf8'),{
        compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022,verbatimModuleSyntax:false}
      }).outputText};
    }
  });
  return {root, revision, load: path => import(pathToFileURL(join(root,path)).href)};
}
