//! # Traits: Defining Shared Behavior (Chapter 10.2)

// 1. DEFINING A TRAIT
pub trait Summary {
    // Required method (implementors MUST define this)
    fn summarize_author(&self) -> String;

    // Default method (implementors get this for free, or can override it)
    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.summarize_author())
    }
}

struct NewsArticle {
    headline: String,
    author: String,
}

struct Tweet {
    username: String,
    content: String,
}

// 2. IMPLEMENTING A TRAIT
impl Summary for NewsArticle {
    fn summarize_author(&self) -> String {
        self.author.clone()
    }

    // Overriding the default implementation
    fn summarize(&self) -> String {
        format!("{}, by {}", self.headline, self.author)
    }
}

impl Summary for Tweet {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }

    // Uses the default `summarize()` implementation automatically!
}

// 3. TRAITS AS PARAMETERS (impl Trait syntax)
fn notify(item: &impl Summary) {
    println!("Alert: {}", item.summarize());
}

// 4. TRAIT BOUND SYNTAX (Useful when forcing two parems to be the same type)
fn notify_both<T: Summary>(item1: &T, item2: &T) {
    println!("1: {} | 2: {}", item1.summarize(), item2.summarize());
}

fn main() {
    let article = NewsArticle {
        headline: String::from("Rust 2026 Release"),
        author: String::from("Ferris"),
    };

    let tweet1 = Tweet {
        username: String::from("rustacean"),
        content: String::from("Traits are awesome!"),
    };

    let tweet2 = Tweet {
        username: String::from("dev_shivam"),
        content: String::from("Learngin Rust systematically."),
    };

    notify(&article);
    notify(&tweet1);
    notify_both(&tweet1, &tweet2);

    println!("shivam's tweet's content is: {}", tweet2.content);
}
