use cantrip_api::*;
use cantrip_mechanics::{renown, statics};
use cantrip_oracle as oracle;

/// "It has vigilance and "{T}: Add one mana of any color."" (CR 613.1f, layer 6): one sentence and so one continuous effect, the
/// keyword and the mana ability this card lists as its delayed ability.
fn have_vigilance_and_any_color(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Vigilance);
    statics::grant_delayed_ability(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[renown::renown::<1>("Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes renowned.)")],
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    statics: &[static_ability(
        Layer::Ability,
        renown::itself_while_renowned,
        have_vigilance_and_any_color,
        "As long as this creature is renowned, it has vigilance and \"{T}: Add one mana of any color.\"",
    )],
    ..oracle::HONORED_HIERARCH
};
