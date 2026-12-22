use cantrip_api::*;
use cantrip_mechanics::{discover, effects, history, triggers};
use cantrip_oracle as oracle;

/// "Put a bore counter on this artifact. Then if there are three or more bore counters on it, remove those counters and
/// transform it": the ability has no instruction after the transform that depends on it, so whether there were three is not read.
fn bore_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_then_transform_at_three::<{ CounterKind::Bore as usize }>(g, item)?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::permanent_spell_cast_with_this_permanents_mana),
            discover::discover_that_spells_mana_value,
            "Whenever you cast a permanent spell using mana produced by Tecutlan, the Searing Rift, discover X, where X is that spell's mana value.",
        ),
    ],
    mana_told_apart: ManaAsked::OWN,
    ..oracle::TECUTLAN_THE_SEARING_RIFT
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::discard_any_number_then_draw_that_many_plus_one, "When Brass's Tunnel-Grinder enters, discard any number of cards, then draw that many cards plus one."),
        triggered(
            triggers::YOUR_END_STEP,
            bore_counter,
            "At the beginning of your end step, if you descended this turn, put a bore counter on Brass's Tunnel-Grinder. Then if there are three or more bore counters on it, remove those counters and transform it.",
        )
        .condition(history::descended_this_turn),
    ],
    back: Some(&BACK),
    ..oracle::BRASSS_TUNNEL_GRINDER
};
