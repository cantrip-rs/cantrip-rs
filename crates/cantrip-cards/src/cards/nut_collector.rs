use cantrip_api::*;
use cantrip_mechanics::statics::{all_of_subtype, plus_pt, source_has_threshold};
use cantrip_mechanics::{effects, lands, tokens, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

const MAY_CREATE_A_SQUIRREL: Question = Question::new(
    "CreateToken",
    "create a 1/1 green Squirrel creature token?",
    "A 1/1 green Squirrel creature token",
    "Create a Squirrel",
    "Don't",
);

/// "You may create a 1/1 green Squirrel creature token" (CR 111.4, 608.2d).
fn may_create_a_squirrel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_CREATE_A_SQUIRREL))? {
        tokens::create(g, item.controller, &tokens::SQUIRREL, 1)?;
    }
    Ok(())
}

/// "All Squirrels ... as long as there are seven or more cards in your graveyard" (CR 207.2c, 611.3a): every Squirrel, whoever
/// controls it, the type a word of this card's own text (CR 612.2).
fn squirrels_with_threshold(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    all_of_subtype::<{ lands::sub(Subtype::Squirrel) }>(q, source, affected, so_far) && source_has_threshold(q, source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_UPKEEP, may_create_a_squirrel, "At the beginning of your upkeep, you may create a 1/1 green Squirrel creature token.")],
    statics: &[static_ability(
        Layer::PtModify,
        squirrels_with_threshold,
        plus_pt::<2, 2>,
        "Threshold \u{2014} All Squirrels get +2/+2 as long as there are seven or more cards in your graveyard.",
    )],
    ..oracle::NUT_COLLECTOR
};
