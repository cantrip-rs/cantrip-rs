use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::half_chosen_to_sacrifice;
use cantrip_oracle as oracle;

/// "Each player sacrifices half the non-God creatures they control of their choice, rounded down" (CR 701.21a, 101.4, 107.1a): each
/// player in turn order chooses, all on the board as it is before anything is sacrificed (the ruling), the number being half of the
/// non-God creatures they control; then every choice is sacrificed at once. Of those a player may be made to sacrifice (CR 101.2), a
/// player with fewer than the half available sacrifices all of those.
fn each_player_sacrifices_half(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut doomed: Vec<(PlayerId, ObjectId)> = Vec::new();
    let god = g.words(item.object).subtype(Subtype::God);
    let players: Vec<PlayerId> = g.state().apnap().collect();
    cantrip_mechanics::players::each_in_turn(g, &players, |g, who| {
        let creatures: Vec<ObjectId> = g.permanents_of(who).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && !g.chars(id).has_subtype(god)).collect();
        let chosen = half_chosen_to_sacrifice(g, who, item.object, creatures, false)?;
        doomed.extend(chosen.into_iter().map(|id| (who, id)));
        Ok(())
    })?;
    g.sacrifice_each(&doomed);
    Ok(())
}

/// "Whenever a player sacrifices another creature" (CR 701.21a, 603.10a): any player's creature but Zodiark, as it last was
/// on the battlefield. Looking back, Zodiark sacrificed would see its own sacrifice, so "another" is tested: it does not trigger.
fn a_player_sacrifices_another_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, reason: ZoneReason::Sacrifice, .. }
            if *old != me.source && from.is(ZoneKind::Battlefield) && q.chars(*old).is(CardType::Creature) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            cantrip_mechanics::triggers::THIS_ENTERS,
            each_player_sacrifices_half,
            "When Zodiark enters, each player sacrifices half the non-God creatures they control of their choice, rounded down.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_player_sacrifices_another_creature),
            plus_one_counter_on_this,
            "Whenever a player sacrifices another creature, put a +1/+1 counter on Zodiark.",
        ),
    ],
    ..oracle::ZODIARK_UMBRAL_GOD
};
