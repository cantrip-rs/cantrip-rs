use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "{1}, Remove X storage counters from this land: Add X mana in any combination of {G} and/or {W}." (CR 605.1a, 106.1b,
/// 107.3): a mana ability with no {T}, X the counters removed, none too.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{1}, {T}"), effects::counters_on_self::<{ CounterKind::Storage as usize }, 1>, "{1}, {T}: Put a storage counter on this land."),
        mana_ability(
            cost("{1}").and(remove_any_number_of_counters(CounterKind::Storage)),
            mana::announced_x_in_any_combination::<{ ColorSet::of(Color::Green).0 | ColorSet::of(Color::White).0 }>(),
            "{1}, Remove X storage counters from this land: Add X mana in any combination of {G} and/or {W}.",
        )
        .x_is_mana_amount(),
    ],
    ..oracle::SALTCRUSTED_STEPPE
};
