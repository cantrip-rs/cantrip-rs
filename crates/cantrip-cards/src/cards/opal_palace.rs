use cantrip_api::*;
use cantrip_mechanics::commander;
use cantrip_oracle as oracle;

/// Your commander (CR 903.3) entering from the stack (CR 614.12), with "this mana" spent to cast it, having been cast from the
/// command zone at least once: there are counters to add.
fn your_commander_enters_having_used_its_mana(q: &dyn Query, me: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    let Proposal::ZoneChange(z) = proposal else { return false };
    z.from.is(ZoneKind::Stack) && z.to.is(ZoneKind::Battlefield) && counters_for(q, me, z.object) > 0
}

/// A counter for each time the commander has been cast from the command zone, the latest among them, for each of "this mana" you
/// spent on it (the 2020-11-10 rulings). "This mana" is what the text of an Opal Palace made (`Event::ManaSpent`'s `rides`, CR
/// 106.6), not mana another ability of the same land did. 0 for a spell that is not your commander.
fn counters_for(q: &dyn Query, me: &Asker, spell: ObjectId) -> u32 {
    let obj = q.state().obj(spell);
    let Some(identity) = obj.commander_id.filter(|_| obj.owner == me.controller) else { return 0 };
    let palace = q.card_id(&CARD);
    let this_mana: u32 = q
        .history()
        .this_turn()
        .iter()
        .filter_map(|r| match r.event {
            Event::ManaSpent { player, on, cast: true, mana, rider: 1.., rides, .. } if on == spell && player == me.controller && rides == palace => {
                Some(mana.total())
            }
            _ => None,
        })
        .sum();
    this_mana * q.history().commander_casts_from_command_zone(q.state(), identity)
}

fn add_the_counters(q: &dyn Query, me: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += counters_for(q, me, z.object) as i32;
    }
}

/// "Add one mana of any color in your commander's color identity" (CR 605.1a, 903.4f): nothing with no commander or a colorless
/// one. "If you spend this mana to cast your commander, it enters with ..." (CR 614.1c) is an effect of the mana, for as long as
/// the mana lasts, wherever the Palace has gone: one effect for each player counts all such mana of theirs.
fn add_commander_mana(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    g.add_mana(asker.controller, color.mana(), 1);
    let rule = EffectKind::ReplacementRule { card: g.card_id(&CARD), index: 0, value: 0, player: None };
    if !g.state().effects.iter().any(|e| e.controller == asker.controller && e.kind == rule) {
        g.add_player_effect(asker.controller, asker.source, rule, Duration::Indefinite);
    }
    Ok(())
}

const IF_SPENT: &str = "If you spend this mana to cast your commander, it enters with a number of additional +1/+1 counters on it equal to the number of times it's been cast from the command zone this game.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            cost("{1}, {T}"),
            add_any_color(1).by(add_commander_mana).when_spent(0),
            "{1}, {T}: Add one mana of any color in your commander's color identity. If you spend this mana to cast your commander, it enters with a number of additional +1/+1 counters on it equal to the number of times it's been cast from the command zone this game.",
        )
        .colors_from(commander::colors),
    ],
    // What rides the mana (`Adds::when_spent`), so that it is told apart in the pool, in its payment and in the history. It never
    // triggers: "if you spend this mana" is no triggered ability (CR 603.1), and the replacement effect does what it says.
    delayed: &[triggered(when_asked(EventMask::SPELL_CAST, |_, _, _| None), no_effect, IF_SPENT)],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        your_commander_enters_having_used_its_mana,
        add_the_counters,
        "enters with additional +1/+1 counters",
    )
    .text(IF_SPENT)],
    ..oracle::OPAL_PALACE
};
