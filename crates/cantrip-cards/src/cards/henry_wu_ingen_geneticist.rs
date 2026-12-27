use cantrip_api::*;
use cantrip_mechanics::{effects, exploit, statics, tokens};
use cantrip_oracle as oracle;

/// "Henry Wu and other Human creatures you control": Henry Wu whatever he is, the others as the earlier layers made them (CR 613.1f), the
/// type in the words of this card's text (CR 612.2).
fn henry_wu_and_other_humans_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected == source
        || (statics::other_creatures_you_control(q, source, affected, so_far) && so_far.has_subtype(q.words(source).subtype(Subtype::Human)))
}

/// "Draw a card. If the exploited creature had power 3 or greater, create a Treasure token." (CR 608.2h): its power as it last was on the
/// battlefield.
fn draw_and_maybe_create_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    g.end_sentence();
    if item.subject.object().is_some_and(|creature| g.chars(creature).power.is_some_and(|power| power >= 3)) {
        tokens::create_a_treasure(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        exploit::CREATURE_YOU_CONTROL_EXPLOITS_A_NON_HUMAN_CREATURE,
        draw_and_maybe_create_a_treasure,
        "Whenever a creature you control exploits a non-Human creature, draw a card. If the exploited creature had power 3 or greater, create a Treasure token.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        henry_wu_and_other_humans_you_control,
        statics::grant_delayed_ability,
        "Henry Wu and other Human creatures you control have exploit.",
    )],
    delayed: &[exploit::EXPLOIT],
    ..oracle::HENRY_WU_INGEN_GENETICIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
