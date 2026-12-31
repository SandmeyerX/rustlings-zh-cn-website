use crate::exercise::{Exercise, Info};
use crate::{EN_RUSTLINGS_DIR, RUSTLINGS_DIR};
use anyhow::{Context, Result, bail};
use itertools::Itertools;
use std::{
    collections::HashSet,
    fs::File,
    io::Write,
    path::{Path, PathBuf},
    sync::LazyLock,
};

/// Starlight 内容根目录，练习页生成到 `<BUILD_DIR>/<locale>/exercises/`
static BUILD_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    std::env::var_os("BUILD_DIR")
        .unwrap_or("src/content/docs/".into())
        .into()
});

const INFO_FILE: &str = "info.toml";
const EXERCISE_TEMPLATE: &str = "src-builder/ex_template.mdx";
const TEMPLATE: &str = "src-builder/template.mdx";

/// 生成页面上所有用户可见的字符串，每种语言一份
#[derive(Debug, Clone, Copy)]
pub struct Labels {
    /// 「题目」Tab 标签
    pub task: &'static str,
    /// 「答案」Tab 标签
    pub solution: &'static str,
    pub test_required: &'static str,
    pub test_not_required: &'static str,
    pub check_required: &'static str,
    pub check_not_required: &'static str,
    pub clippy_strict: &'static str,
    pub clippy_friendly: &'static str,
    /// 练习没有提示时显示的内容
    pub hint_fallback: &'static str,
    /// 提示折叠框标题
    pub hint_summary: &'static str,
}

const ZH_CN_LABELS: Labels = Labels {
    task: "题目",
    solution: "答案",
    test_required: "需要测试",
    test_not_required: "无需测试",
    check_required: "需要检查",
    check_not_required: "无需检查",
    clippy_strict: "严厉 clippy",
    clippy_friendly: "友好 clippy",
    hint_fallback: "暂无提示",
    hint_summary: "没有思路？点击展开提示",
};

const EN_LABELS: Labels = Labels {
    task: "Task",
    solution: "Solution",
    test_required: "Test required",
    test_not_required: "No test needed",
    check_required: "Check required",
    check_not_required: "No check needed",
    clippy_strict: "Strict clippy",
    clippy_friendly: "Friendly clippy",
    hint_fallback: "No hint yet",
    hint_summary: "Stuck? Click to expand the hint",
};

/// 一次运行生成中英双语练习页
pub fn build_all() -> Result<()> {
    build_locale("zh-cn", &RUSTLINGS_DIR, &ZH_CN_LABELS)?;
    build_locale("en", &EN_RUSTLINGS_DIR, &EN_LABELS)?;
    Ok(())
}

fn build_locale(locale: &str, source_dir: &Path, labels: &Labels) -> Result<()> {
    let out_dir = BUILD_DIR.join(locale).join("exercises");
    generate_locale(&out_dir, source_dir, labels)
}

fn generate_locale(out_dir: &Path, source_dir: &Path, labels: &Labels) -> Result<()> {
    std::fs::create_dir_all(out_dir)
        .with_context(|| format!("creating output directory {}", out_dir.display()))?;

    let info = Info::parse_file(source_dir.join(INFO_FILE), source_dir)
        .with_context(|| format!("parsing exercise metadata from {}", source_dir.display()))?;

    // 分组按组名排序，保证输出顺序稳定
    let mut grouped: Vec<(String, Vec<&Exercise>)> = info
        .exercises
        .iter()
        .into_group_map_by(|ex| ex.group.clone())
        .into_iter()
        .collect();
    grouped.sort_by(|a, b| a.0.cmp(&b.0));

    let mut generated: HashSet<PathBuf> = HashSet::new();
    for (group, exs) in grouped {
        let mut group_template = String::new();
        for ex in &exs {
            group_template.push('\n');
            group_template.push_str(&build_exercise_template(ex, labels, source_dir)?);
        }

        // `group` 只是展示键，README 从练习元数据显式解析
        let readme_path = group_readme_path(&group, &exs)?;
        let readme = match readme_path {
            Some(path) => {
                let content = std::fs::read_to_string(path)
                    .with_context(|| format!("reading group README {}", path.display()))?;
                clean_markdown(&content)
            }
            None => String::new(),
        };

        let template = build_template(&group, &readme, &group_template)?;
        let output_path = out_dir.join(Path::new(&group).with_added_extension("mdx"));
        let mut mdx = File::create(&output_path)
            .with_context(|| format!("creating generated page {}", output_path.display()))?;
        mdx.write_all(template.as_bytes())
            .with_context(|| format!("writing generated page {}", output_path.display()))?;
        generated.insert(output_path);
    }

    cleanup_stale(out_dir, &generated)?;
    Ok(())
}

/// 删除该目录中本次未生成的顶层 `.mdx`（不递归、不碰其他文件）
fn cleanup_stale(out_dir: &Path, generated: &HashSet<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(out_dir)
        .with_context(|| format!("reading output directory {}", out_dir.display()))?
    {
        let path = entry?.path();
        if path.extension().and_then(|e| e.to_str()) != Some("mdx") || generated.contains(&path) {
            continue;
        }
        std::fs::remove_file(&path)
            .with_context(|| format!("removing stale page {}", path.display()))?;
    }
    Ok(())
}

/// 返回分组关联的 README 路径，拒绝不一致的元数据。
fn group_readme_path<'a>(group: &str, exercises: &[&'a Exercise]) -> Result<Option<&'a Path>> {
    let Some(first) = exercises.first() else {
        return Ok(None);
    };

    let path = first.readme_path.as_deref();
    if exercises
        .iter()
        .any(|exercise| exercise.readme_path.as_deref() != path)
    {
        bail!("exercises in group {group} refer to different README paths");
    }

    Ok(path)
}

/// 将每级标题都降一级
fn clean_markdown(md: &str) -> String {
    let mut out = String::with_capacity(md.len() + 16);
    for line in md.lines() {
        let t = line.trim_start();
        if t.starts_with('#') {
            // HACK: 没有正确处理第 6 级标题
            // 标准 Markdown（CommonMark）最多 6 级标题
            out.push('#');
            out.push_str(t);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    // 去除末尾一个换行
    out.pop();

    out
}

fn build_template(title: &str, readme: &str, exs_temp: &str) -> Result<String> {
    let template = std::fs::read_to_string(TEMPLATE)
        .with_context(|| format!("reading page template {TEMPLATE}"))?;
    Ok(template
        .replace("%{{TITLE}}%", title)
        .replace("%{{DESCRIPTION}}%", title)
        .replace("%{{README}}%", readme)
        .replace("%{{EXERCISES}}%", exs_temp))
}

fn build_exercise_template(ex: &Exercise, labels: &Labels, source_dir: &Path) -> Result<String> {
    let template = std::fs::read_to_string(EXERCISE_TEMPLATE)
        .with_context(|| format!("reading exercise template {EXERCISE_TEMPLATE}"))?;
    let hint = match ex.hint.as_deref() {
        Some(hint) => escape_mdx_text(hint),
        None => labels.hint_fallback.to_string(),
    };

    Ok(template
        .replace("%{{NAME}}%", &ex.name)
        .replace("%{{TASK_LABEL}}%", labels.task)
        .replace("%{{SOLUTION_LABEL}}%", labels.solution)
        .replace("%{{HINT_SUMMARY}}%", labels.hint_summary)
        .replace(
            "%{{TEST_LABEL}}%",
            if ex.need_test {
                labels.test_required
            } else {
                labels.test_not_required
            },
        )
        .replace(
            "%{{CHECK_LABEL}}%",
            if ex.need_check {
                labels.check_required
            } else {
                labels.check_not_required
            },
        )
        .replace(
            "%{{CLIPPY_LABEL}}%",
            if ex.strict_clippy {
                labels.clippy_strict
            } else {
                labels.clippy_friendly
            },
        )
        .replace("%{{CONTENT}}%", &ex.content)
        .replace("%{{SOLUTION}}%", &ex.solution)
        .replace("%{{HINT}}%", &hint)
        .replace(
            "%{{EXERCISE_FILE_PATH}}%",
            &build_code_block_title(&ex.path, source_dir),
        )
        .replace(
            "%{{SOLUTION_FILE_PATH}}%",
            &build_code_block_title(&ex.solution_path, source_dir),
        ))
}

/// 转义 MDX 会误解析为 JSX 的字符（`{` `}` `<`）
///
/// 提示等文本中的 `{`（如 `StructLike { named_field: bool }`）会被 MDX
/// 当作 JS 表达式导致构建失败；反引号行内代码段内的内容原样保留。
fn escape_mdx_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_code = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '`' {
            // 连续反引号整体原样复制，并切换行内代码状态
            while chars.peek() == Some(&'`') {
                out.push(chars.next().unwrap());
            }
            out.push(c);
            in_code = !in_code;
            continue;
        }
        if in_code {
            out.push(c);
            continue;
        }
        match c {
            '{' => out.push_str("&#123;"),
            '}' => out.push_str("&#125;"),
            '<' => out.push_str("&lt;"),
            _ => out.push(c),
        }
    }
    out
}

/// 构建代码块标题
///
/// 去除代码文件路径中的源仓库目录前缀，并统一分隔符 `\` 为 `/`
fn build_code_block_title(path: &Path, source_dir: &Path) -> String {
    path.strip_prefix(source_dir)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exercise_with_readme(readme_path: Option<PathBuf>) -> Exercise {
        Exercise {
            name: "example".into(),
            path: PathBuf::from("exercises/example.rs"),
            solution_path: PathBuf::from("solutions/example.rs"),
            group: "example".into(),
            readme_path,
            content: String::new(),
            solution: String::new(),
            hint: None,
            need_test: true,
            strict_clippy: false,
            need_check: true,
        }
    }

    #[test]
    fn group_without_directory_has_no_readme() {
        let exercise = exercise_with_readme(None);
        assert_eq!(group_readme_path("example", &[&exercise]).unwrap(), None);
    }

    #[test]
    fn group_uses_explicit_readme_path_not_group_name() {
        let path = PathBuf::from("exercises/source-dir/README.md");
        let exercise = exercise_with_readme(Some(path.clone()));
        assert_eq!(
            group_readme_path("display-group", &[&exercise]).unwrap(),
            Some(path.as_path())
        );
    }

    #[test]
    fn group_rejects_conflicting_readme_paths() {
        let first = exercise_with_readme(Some(PathBuf::from("one/README.md")));
        let second = exercise_with_readme(Some(PathBuf::from("two/README.md")));
        assert!(group_readme_path("group", &[&first, &second]).is_err());
    }

    #[test]
    fn code_block_title_strips_source_dir() {
        let source = PathBuf::from("/repo/en");
        assert_eq!(
            build_code_block_title(Path::new("/repo/en/exercises/x.rs"), &source),
            "exercises/x.rs"
        );
        assert_eq!(
            build_code_block_title(Path::new("/other/x.rs"), &source),
            "/other/x.rs"
        );
    }

    #[test]
    fn escape_mdx_text_skips_inline_code() {
        assert_eq!(escape_mdx_text("a { b `c { d` e"), "a &#123; b `c { d` e");
        assert_eq!(escape_mdx_text("Vec<T>"), "Vec&lt;T>");
        assert_eq!(
            escape_mdx_text("enum E {\n    StructLike { named_field: bool },\n}"),
            "enum E &#123;\n    StructLike &#123; named_field: bool &#125;,\n&#125;"
        );
    }

    #[test]
    fn cleanup_stale_removes_only_stale_mdx() {
        let tmp = temp_dir("cleanup-stale");
        std::fs::write(tmp.join("keep.mdx"), "keep").unwrap();
        std::fs::write(tmp.join("drop.mdx"), "drop").unwrap();
        std::fs::write(tmp.join("notes.txt"), "notes").unwrap();

        let mut generated = HashSet::new();
        generated.insert(tmp.join("keep.mdx"));

        cleanup_stale(&tmp, &generated).unwrap();

        assert!(tmp.join("keep.mdx").exists());
        assert!(tmp.join("notes.txt").exists());
        assert!(!tmp.join("drop.mdx").exists());

        cleanup_temp(&tmp);
    }

    #[test]
    fn generate_locale_writes_pages_and_cleans_stale() {
        let tmp = temp_dir("generate-locale");
        let src = tmp.join("src");
        let out = tmp.join("out");

        std::fs::create_dir_all(src.join("exercises/00_intro")).unwrap();
        std::fs::create_dir_all(src.join("solutions/00_intro")).unwrap();
        std::fs::write(src.join("exercises/00_intro/intro1.rs"), "fn main() {}\n").unwrap();
        std::fs::write(
            src.join("solutions/00_intro/intro1.rs"),
            "fn main() {\n    println!(\"done\");\n}\n",
        )
        .unwrap();
        std::fs::write(src.join("exercises/00_intro/README.md"), "# Intro\n").unwrap();
        std::fs::write(
            src.join("info.toml"),
            "[[exercises]]\nname = \"intro1\"\ndir = \"00_intro\"\ntest = false\n",
        )
        .unwrap();

        generate_locale(&out, &src, &EN_LABELS).unwrap();

        let page = std::fs::read_to_string(out.join("00_intro.mdx")).unwrap();
        assert!(page.contains("label=\"Task\""));
        assert!(page.contains("No test needed"));
        assert!(page.contains("No hint yet"));
        assert!(page.contains("# Intro"));
        // 答案内容已注入，且没有遗留占位符
        assert!(page.contains("done"));
        assert!(!page.contains("%{{"));

        // 重新生成时清理陈旧页面，但保留非 .mdx 文件
        std::fs::write(out.join("stale.mdx"), "stale").unwrap();
        std::fs::write(out.join("notes.txt"), "notes").unwrap();
        generate_locale(&out, &src, &EN_LABELS).unwrap();

        assert!(!out.join("stale.mdx").exists());
        assert!(out.join("notes.txt").exists());
        assert!(out.join("00_intro.mdx").exists());

        cleanup_temp(&tmp);
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("rustlings-builder-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn cleanup_temp(dir: &Path) {
        let _ = std::fs::remove_dir_all(dir);
    }
}
