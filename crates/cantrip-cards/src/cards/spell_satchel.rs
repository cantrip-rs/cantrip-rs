use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// "Magecraft — Whenever you cast or copy an instant or sorcery spell, put a book counter on this artifact." (CR 207.2c, 603.2, 122.1)
/// "{T}, Remove a book counter from this artifact: Add {C}." is a mana ability (CR 605.1a); the counter is part of the cost (CR 602.1, 118.3),
/// so with none the ability can't be activated. "{3}, {T}, Remove three book counters from this artifact: Draw a card." (CR 602.1, 118.3)
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            MAGECRAFT,
            effects::counters_on_self::<{ CounterKind::Book as usize }, 1>,
            "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, put a book counter on this artifact.",
        ),
        mana_ability(TAP.and(remove_counters(CounterKind::Book, 1)), add(Mana::C), "{T}, Remove a book counter from this artifact: Add {C}."),
        ability(cost("{3}, {T}").and(remove_counters(CounterKind::Book, 3)), |g, item| effects::draw(g, item, 1), "{3}, {T}, Remove three book counters from this artifact: Draw a card."),
    ],
    ..oracle::SPELL_SATCHEL
};
