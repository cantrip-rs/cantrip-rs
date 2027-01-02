use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            cost("{1}").and(TAP),
            add_each(&[Mana::U, Mana::B, Mana::R]).only_for(ManaRestriction::INSTANT_OR_SORCERY_SPELLS),
            "{1}, {T}: Add {U}{B}{R}. Spend this mana only to cast instant and/or sorcery spells.",
        ),
        triggered(
            THIS_DIES,
            effects::return_first_target_to_hand,
            "When Cormela dies, return up to one target instant or sorcery card from your graveyard to your hand.",
        )
        .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD.optional()]),
    ],
    ..oracle::CORMELA_GLAMOUR_THIEF
};
