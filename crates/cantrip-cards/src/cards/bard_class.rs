use cantrip_api::*;
use cantrip_mechanics::{banding, class, library};
use cantrip_oracle as oracle;

/// "Legendary creatures you control enter with an additional +1/+1 counter on them." (CR 614.1c, 122.6): a legendary creature
/// entering under this ability's controller, whatever it is; this Class is not a creature, so it never applies to itself.
fn legendary_creature_enters_with_a_counter(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.controller == asker.controller
            && banding::legendary_creature(q, z.object))
}

/// One +1/+1 counter on the creature as it enters (CR 614.1c, 122.6).
fn add_a_counter(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += 1;
    }
}

/// "Legendary spells you cast cost {R}{G} less to cast. This effect reduces only the amount of colored mana you pay." at level 2
/// and up (CR 601.2f, 118.7, 717.2a): a legendary spell its controller casts, and only its colored mana comes off, never generic
/// mana (`CostDelta::less_colored_only`).
fn legendary_spells_cost_rg_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player != q.controller(source) || class::level(q, source) < 2 || !q.chars(spell).supertypes.legendary {
        return CostDelta::NONE;
    }
    CostDelta::less_colored_only(mana("{R}{G}"))
}

/// "Whenever you cast a legendary spell" (CR 603.2, 205.4d): a legendary spell of any type its controller casts.
fn you_cast_a_legendary_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.chars(*spell).supertypes.legendary => Fired::PLAIN,
        _ => None,
    }
}

/// "Exile the top two cards of your library. You may play them this turn." (CR 608.2c): the library helper exiles and grants the play.
fn exile_two_you_may_play_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_play_this_turn(g, item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        class::level_two("{R}{G}", "{R}{G}: Level 2"),
        class::level_three("{3}{R}{G}", "{3}{R}{G}: Level 3"),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_legendary_spell),
            exile_two_you_may_play_this_turn,
            "Whenever you cast a legendary spell, exile the top two cards of your library. You may play them this turn.",
        )
        .only_if(class::level_at_least::<3>),
    ],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        legendary_creature_enters_with_a_counter,
        add_a_counter,
        "enters with an additional +1/+1 counter",
    )],
    cost_changes: &[legendary_spells_cost_rg_less],
    ..oracle::BARD_CLASS
};
