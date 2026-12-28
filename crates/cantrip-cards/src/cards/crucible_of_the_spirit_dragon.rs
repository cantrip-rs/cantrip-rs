use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{1}, {T}"), effects::counters_on_self::<{ CounterKind::Storage as usize }, 1>, "{1}, {T}: Put a storage counter on this land."),
        // "Add X mana in any combination of colors. Spend this mana only to cast Dragon spells or activate abilities of Dragons."
        // (CR 106.1b, 106.6, 605.1a): X is the counters removed; "abilities of Dragons" are those of permanents (CR 109.2).
        mana_ability(
            TAP.and(remove_any_number_of_counters(CounterKind::Storage)),
            mana::announced_x_in_any_combination::<0b11111>()
                .only_for(ManaRestriction::Subtypes(SubtypeSpells::of(Subtype::Dragon).or_abilities_of_permanents())),
            "{T}, Remove X storage counters from this land: Add X mana in any combination of colors. Spend this mana only to cast Dragon spells or activate abilities of Dragons.",
        )
        .x_is_mana_amount(),
    ],
    ..oracle::CRUCIBLE_OF_THE_SPIRIT_DRAGON
};
