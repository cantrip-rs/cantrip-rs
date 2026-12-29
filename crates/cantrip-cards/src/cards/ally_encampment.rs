use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Spend this mana only to cast an Ally spell" (CR 106.6): any spell with the subtype, a changeling's or a kindred one too
/// (the ruling), and no ability of an Ally. "Ally" is a creature type word of this text (CR 612.2), read as the mana is added.
/// "Return target Ally you control to its owner's hand" (CR 115.1, 205.3m): a permanent with the type, of its controller.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            TAP,
            add_any_color(1).only_for(ManaRestriction::Subtypes(SubtypeSpells::of(Subtype::Ally))),
            "{T}: Add one mana of any color. Spend this mana only to cast an Ally spell.",
        ),
        ability(
            cost("{1}, {T}").and(SACRIFICE_THIS),
            effects::return_first_target_to_hand,
            "{1}, {T}, Sacrifice this land: Return target Ally you control to its owner's hand.",
        )
        .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Ally) }>)]),
    ],
    ..oracle::ALLY_ENCAMPMENT
};
