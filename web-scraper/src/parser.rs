use colored::Colorize;
use scraper::Html;
use std::collections::HashSet;
use url::Url;

pub fn parse_page(html: &str, url: &Url) {
    let document = Html::parse_document(html);

    parse_title(&document);
    parse_headings(&document);
    parse_links(&document, url);
    parse_images(&document);
}

fn parse_title(document: &Html) {
    let selector = scraper::Selector::parse("title").unwrap();
    println!("{}", String::from("Titles").red());
    for element in document.select(&selector) {
        let title = element.text().collect::<String>().trim().to_string();
        println!("{}", title.green());
    }
    println!();
}

fn parse_headings(document: &Html) {
    let selector = scraper::Selector::parse("h1, h2, h3, h4, h5, h6").unwrap();
    println!("{}", String::from("Headings").red());
    for element in document.select(&selector) {
        let heading = element.text().collect::<String>().trim().to_string();
        println!("{}", heading.green());
    }
    println!();
}

fn parse_links(document: &Html, url: &Url) {
    let mut set: HashSet<String> = HashSet::new();
    let selector = scraper::Selector::parse("a").unwrap();
    println!("{}", "Links".red());
    for element in document.select(&selector) {
        if let Some(href) = element.value().attr("href") {
            if let Ok(link) = url.join(href) {
                set.insert(link.to_string());
            }
        }
    }
    for link in &set {
        println!("{}", link.green());
    }
    println!();
}

fn parse_images(document: &Html) {
    let selector = scraper::Selector::parse("img").unwrap();
    println!("{}", String::from("Images").red());
    for element in document.select(&selector) {
        if let Some(href) = element.value().attr("src") {
            println!("{}", href.green());
        }
    }
    println!();
}
