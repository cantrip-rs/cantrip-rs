use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You may spend white mana as though it were red mana." (CR 609.4b): its controller, for every payment they make - a spell,
/// an ability, a special action, an "unless pays" - spends a unit of white mana as though it were red, if they choose, while
/// it is on the battlefield. The cost is not changed, nor what was spent: the mana is still white. The colors are read
/// through its words (CR 612), so a text change makes them other colors.
fn white_as_red(q: &dyn Query, asker: &Asker, spending: &SpendingAsked, mana: Mana, other: Mana) -> bool {
    let words = q.words(asker.source);
    spending.player == asker.controller && mana == words.color(Color::White).mana() && other == words.color(Color::Red).mana()
}

pub static CARD: CardDef = CardDef { spend_as_though: &[white_as_red], ..oracle::SUNGLASSES_OF_URZA };
