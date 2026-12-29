use cantrip_api::*;
use cantrip_mechanics::history::creatures_died_this_turn_that;
use cantrip_mechanics::triggers::{THIS_ENTERS, YOUR_END_STEP};
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "If another Human died under your control this turn" (CR 603.4, 700.4): a creature that was a Human as it last existed on the
/// battlefield (last known information, CR 608.2h), that its controller controlled as it died, and that is not this creature itself.
/// Judged as the trigger event happens and again as the ability resolves.
fn another_human_died_under_your_control_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    let human = q.words(asker.source).subtype(Subtype::Human);
    let source = asker.source;
    creatures_died_this_turn_that(q, Some(asker.controller), |known| known.id != source && known.subtypes.has(human)) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_human_soldiers::<2>, "When this creature enters, create two 1/1 white Human Soldier creature tokens."),
        triggered(YOUR_END_STEP, tokens::create_a_food_token, "At the beginning of your end step, if another Human died under your control this turn, create a Food token.")
            .condition(another_human_died_under_your_control_this_turn),
    ],
    ..oracle::WHITE_GLOVE_GOURMAND
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER, &tokens::FOOD];
