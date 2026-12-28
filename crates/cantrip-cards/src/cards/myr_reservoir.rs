use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target Myr card from your graveyard" (CR 115.1, 400.7): a card, not a token, in its controller's graveyard that is a Myr,
/// the word read through the words of this ability's text (CR 612.2).
fn myr_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Myr])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Spend this mana only to cast Myr spells or activate abilities of Myr." (CR 106.6): abilities of permanents (CR 109.2).
        mana_ability(
            TAP,
            add_n(Mana::C, 2).only_for(ManaRestriction::Subtypes(SubtypeSpells::of(Subtype::Myr).or_abilities_of_permanents())),
            "{T}: Add {C}{C}. Spend this mana only to cast Myr spells or activate abilities of Myr.",
        ),
        ability(cost("{3}, {T}"), effects::return_first_target_to_hand, "{3}, {T}: Return target Myr card from your graveyard to your hand.")
            .targets(&[target(myr_card_in_your_graveyard)]),
    ],
    ..oracle::MYR_RESERVOIR
};
