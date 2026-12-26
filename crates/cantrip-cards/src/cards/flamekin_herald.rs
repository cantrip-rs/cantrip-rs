use cantrip_api::*;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "Commander spells you cast" (CR 903.3, 601.2i): a spell this permanent's controller cast whose card is a commander, whoever's
/// it is and wherever it was cast from. A copy of one is no commander.
fn commander_spell_you_cast(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    view.state().obj(affected).commander && statics::spell_you_cast(view, source, affected)
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggers::CASCADE],
    statics: &[static_ability(
        Layer::Ability,
        commander_spell_you_cast,
        statics::grant_delayed_ability,
        "Commander spells you cast have cascade.",
    )
    .everywhere()],
    ..oracle::FLAMEKIN_HERALD
};
