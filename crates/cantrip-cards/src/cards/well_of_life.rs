use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// The intervening "if you control no untapped lands" (CR 603.4): asked as the end step begins, and again as the ability
/// resolves. Only an untapped land you control stops it: a tapped land does not count.
fn you_control_no_untapped_lands(q: &dyn Query, asker: &Asker) -> bool {
    !q.permanents_of(asker.controller).into_iter().any(|id| q.chars(id).is(CardType::Land) && !q.obj(id).tapped)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::gain_life_amount::<2>,
        "At the beginning of your end step, if you control no untapped lands, you gain 2 life.",
    )
    .condition(you_control_no_untapped_lands)],
    ..oracle::WELL_OF_LIFE
};
