use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics::{grant_delayed_ability, plus_pt}, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchant creature" (CR 303.4a) and "Enchanted creature gets +3/+3 and has ward {2}." (CR 613.1f, 613.4c, 702.21a): one
/// sentence in two layers. The ward is this Aura's delayed ability number 0, granted to the creature it is attached to, as
/// Dwarven Mattock's is.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, "Enchanted creature gets +3/+3 and has ward {2}."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<3, 3>, "Enchanted creature gets +3/+3 and has ward {2}.").continues(),
    ],
    delayed: &[triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)")],
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::CRYSTAL_CARAPACE
};
