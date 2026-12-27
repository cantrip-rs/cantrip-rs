use cantrip_api::*;
use cantrip_mechanics::{devoid, statics};
use cantrip_oracle as oracle;

/// "As long as you control another colorless creature" (CR 604.1, 613.1f, 105.2c): only this creature itself, and only while its
/// controller controls another creature with no color, as the layers before this one made it.
fn itself_while_you_control_another_colorless_creature(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source
        && q.state().battlefield().iter().any(|&id| {
            id != source && q.controller(id) == q.controller(source) && q.chars(id).is(CardType::Creature) && q.chars(id).colors.is_empty()
        })
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    statics: &[static_ability(
        Layer::Ability,
        itself_while_you_control_another_colorless_creature,
        statics::have_haste,
        "This creature has haste as long as you control another colorless creature.",
    )],
    ..oracle::ELDRAZI_AGGRESSOR
};
