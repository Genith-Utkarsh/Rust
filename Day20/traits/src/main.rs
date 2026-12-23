
struct NewsArticle {
    headline : String ,
    location : String ,
    author : String ,
    content : String ,
}

struct Tweet {
    username : String ,
    content : String ,
    reply : bool ,
    retweet : bool ,
}

trait Summary {
    fn summarize_author(&self) -> &str;
    fn summarize(&self) -> String {
        String::from("load more..")      // by default 
    }
}

impl Summary for Tweet {
    fn summarize_author(&self) -> &str {
        self.username.as_str()
    }
    fn summarize(&self) -> String {  // this summarize function will run on call not default one
        format!("From {} -> {}", self.username, self.content)
    }
}

impl Summary for NewsArticle {
    fn summarize_author(&self) -> &str {
        self.author.as_str()
    }
    fn summarize(&self) -> String {
        format!("Headline : {} by author : {}", self.headline, self.author)
    }

}

fn main() {
   let some_tweet = Tweet {
        username : String::from("0xSecre"),
        content : String::from("Rust is awesome"),
        reply : true ,
        retweet : true,
   }; 
   news_aggregator(some_tweet);

   let some_news_article = NewsArticle {
        headline : String::from("Rattle") ,
        location : String::from("Metaverse") , 
        author : String::from("Anthropic") ,
        content : String::from("Better than rust ..?") ,
   };
    news_aggregator(some_news_article);
}

fn news_aggregator(source : impl Summary) {      // only source that implements Summary 
    println!("There is news in the market..");
    println!("{}", source.summarize());
}
