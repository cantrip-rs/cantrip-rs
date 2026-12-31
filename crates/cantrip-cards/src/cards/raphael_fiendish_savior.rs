use cantrip_api::*;
use cantrip_mechanics::statics::{have_lifelink, other_permanents_you_control, plus_pt};
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

const FIENDS: &str = "Other Demons, Devils, Imps, and Tieflings you control get +1/+1 and have lifelink.";

/// "Other Demons, Devils, Imps, and Tieflings you control" (CR 205.3m, 613.1f): a Kindred permanent that is no creature among
/// them, the words read through the source's text (CR 612.2).
fn your_other_fiends(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    other_permanents_you_control(q, source, affected, so_far)
        && [Subtype::Demon, Subtype::Devil, Subtype::Imp, Subtype::Tiefling].into_iter().any(|kind| so_far.has_subtype(words.subtype(kind)))
}

/// "If a creature card was put into your graveyard from anywhere this turn" (CR 603.4).
fn a_creature_card_reached_your_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    history::creature_cards_put_into_graveyards_this_turn(q, Some(asker.controller)) > 0
}

fn create_a_devil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DEVIL, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // One effect in two layers (CR 613.6): lifelink in layer 6, then +1/+1 in layer 7c to the same permanents.
    statics: &[
        static_ability(Layer::Ability, your_other_fiends, have_lifelink, FIENDS),
        static_ability(Layer::PtModify, your_other_fiends, plus_pt::<1, 1>, FIENDS).continues(),
    ],
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        create_a_devil,
        "At the beginning of each end step, if a creature card was put into your graveyard from anywhere this turn, create a 1/1 red Devil creature token with \"When this token dies, it deals 1 damage to any target.\"",
    )
    .condition(a_creature_card_reached_your_graveyard)],
    ..oracle::RAPHAEL_FIENDISH_SAVIOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::DEVIL];
