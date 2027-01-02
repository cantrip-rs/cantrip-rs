use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{grant_delayed_ability, plus_pt};
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature gets +2/+0 and has 'Whenever this creature becomes the target of a spell, this creature deals 2 damage
/// to any target.'" (CR 613.6, 613.1f, 613.4c, 115.10): one continuous effect in two layers. The equipped creature is the
/// ability's source, so its damage is that creature's (the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    delayed: &[triggered(
        when(EventMask::BECAME_TARGET, triggers::this_becomes_the_target_of_a_spell),
        effects::damage_first_target::<2>,
        "Whenever this creature becomes the target of a spell, this creature deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    statics: &[
        static_ability(
            Layer::Ability,
            attached_object,
            grant_delayed_ability,
            "Equipped creature gets +2/+0 and has \"Whenever this creature becomes the target of a spell, this creature deals 2 damage to any target.\"",
        ),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0.").continues(),
    ],
    ..oracle::LIVEWIRE_LASH
};
