use ::laravel::console::{Console, command};
use ::laravel::container::Inject;

use crate::parser::Parser;

/// Show what the parser finds in a User-Agent, to check a rule or debug a report.
#[command("browser-detect:parse")]
pub async fn browser_detect_parse(
    /// The User-Agent string, quoted.
    user_agent: String,
    console: &mut Console,
    parser: Inject<Parser>,
) -> u8 {
    let result = parser.parse(&user_agent);

    let yes = |flag: bool| if flag { "yes" } else { "no" };

    console.table(
        ["Property", "Value"],
        [
            ["Device type".to_owned(), result.device_type().to_owned()],
            ["Browser".to_owned(), result.browser_name().to_owned()],
            ["Browser family".to_owned(), result.browser_family().to_owned()],
            ["Browser engine".to_owned(), result.browser_engine().to_owned()],
            ["Platform".to_owned(), result.platform_name().to_owned()],
            ["Platform family".to_owned(), result.platform_family().to_owned()],
            [
                "Device".to_owned(),
                format!("{} {}", result.device_family(), result.device_model())
                    .trim()
                    .to_owned(),
            ],
            ["Bot".to_owned(), yes(result.is_bot()).to_owned()],
            ["In-app".to_owned(), yes(result.is_in_app()).to_owned()],
        ],
    );

    0
}
