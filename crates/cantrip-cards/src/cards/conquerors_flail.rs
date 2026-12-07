use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::opponents_cant_cast_spells_during_your_turn;
use cantrip_mechanics::vivid::plus_one_per_color_among_your_permanents;
use cantrip_oracle as oracle;

/// "As long as this Equipment is attached to a creature, your opponents can't cast spells during your turn" (CR 101.2, 301.5):
/// the shared rule, in force only while the Equipment is attached to a creature. A rule of the Equipment's own, not an ability
/// of the creature.
fn opponents_cant_cast_while_attached(q: &dyn Query, asker: &Asker, caster: PlayerId, from: Zone) -> bool {
    !q.attached_to(asker.source).is_some_and(|host| q.chars(host).is(CardType::Creature)) || opponents_cant_cast_spells_during_your_turn(q, asker, caster, from)
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_one_per_color_among_your_permanents, "Equipped creature gets +1/+1 for each color among permanents you control.")],
    cast_rules: &[opponents_cant_cast_while_attached],
    ..oracle::CONQUERORS_FLAIL
};
