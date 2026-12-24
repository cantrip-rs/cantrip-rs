use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{goad, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a historic spell, create a Treasure token. This ability triggers only once each turn." A cast trigger
/// (CR 603.2, 601.2i): it is put on the stack above the spell and resolves first. `triggers_each_turn(1)` limits it to once
/// each turn.
///
/// "{T}, Sacrifice a Treasure: Goad target creature." Goad (CR 701.15) lasts until the goader's next turn.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_historic_spell),
            tokens::create_a_treasure,
            "Whenever you cast a historic spell, create a Treasure token. This ability triggers only once each turn.",
        )
        .triggers_each_turn(1),
        ability(TAP.and(sacrifice(1, filters::treasure)), goad::goad_first_target, "{T}, Sacrifice a Treasure: Goad target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::GL_IN_DWARF_EMISSARY
};
