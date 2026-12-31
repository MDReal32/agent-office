use super::work_office::{WorkOffice, git};

pub const BLOG_OFFICE: &str = "coordinator: {agent: coordinator}
work:
  projects:
    blog:
      app: {start: open index.html, url: http://localhost:4000}
      release-without-alpha: true
";

/// Has the blog's own repository say how its app is started.
pub fn describe_blog_app(office: &WorkOffice) {
    let blog = office.root().join("blog");
    std::fs::create_dir_all(blog.join(".claude/office")).unwrap();
    std::fs::write(blog.join(".claude/office/office.yml"), BLOG_OFFICE).unwrap();
    git(&blog, &["add", "--all"]);
    git(&blog, &["commit", "--quiet", "-m", "office"]);
    git(&blog, &["push", "--quiet", "origin", "HEAD:main"]);
}
