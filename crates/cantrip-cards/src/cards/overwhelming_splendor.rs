use cantrip_api::*;
use cantrip_mechanics::statics::{base_pt, creatures_enchanted_player_controls};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Creatures enchanted player controls lose all abilities and have base power and toughness 1/1." (CR 613.1f, 613.4b): the same
/// creatures in layer 6 and in layer 7b (CR 613.6).
const TEXT: &str = "Creatures enchanted player controls lose all abilities and have base power and toughness 1/1.";

/// "Enchanted player can't activate abilities that aren't mana abilities or loyalty abilities." (CR 602.5, 605.1a): the rule
/// binds the enchanted player only, to any activated ability they would activate, from any zone. Mana abilities (CR 605.1a) and
/// loyalty abilities of planeswalkers stay open.
fn enchanted_player_activates_only_mana_and_loyalty(q: &dyn Query, asker: &Asker, player: PlayerId, _: ObjectId, def: &ActivatedDef) -> bool {
    q.state().obj(asker.source).attached_player != Some(player) || def.is_mana_ability() || def.cost.is_loyalty()
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PLAYER),
    activation_rules: &[enchanted_player_activates_only_mana_and_loyalty],
    statics: &[
        loses_all_abilities(creatures_enchanted_player_controls, TEXT),
        static_ability(Layer::PtSet, creatures_enchanted_player_controls, base_pt::<1, 1>, TEXT).continues(),
    ],
    ..oracle::OVERWHELMING_SPLENDOR
};
