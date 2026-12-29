use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "When this permanent deals damage to the player who cast Hellish Rebuke" (CR 603.2, 120.2): the Hellish Rebuke that gave this
/// instance of the ability is its giver (`Query::ability_giver`), and the player who cast it is asked of the history (CR 601.2a),
/// whoever controlled it as it resolved (the ruling). A copy that wasn't cast has no such player, so its ability never triggers
/// (the ruling).
fn deals_damage_to_the_player_who_cast_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, target: Target::Player(player), amount, .. } = event else { return None };
    if *source != me.source || *amount == 0 {
        return None;
    }
    let cast = q.history().cast_of(q.ability_giver(me)?)?;
    if cast.player == *player { Fired::PLAIN } else { None }
}

/// "sacrifice this permanent. You lose 2 life." (CR 701.21a, 119.3): "you" is the permanent's controller; each part happens
/// whether or not the other can (the ruling).
fn sacrifice_and_lose_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_self(g, item)?;
    g.end_sentence();
    g.lose_life(item.controller, 2);
    Ok(())
}

/// "Until end of turn, permanents your opponents control gain ..." (CR 611.2a, 611.2c, 613.1f): the permanents they control
/// as it resolves. Each Hellish Rebuke gives an ability of its own, so two give two (the ruling).
fn rebuke_their_permanents(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let ability = AbilityRef::delayed(item.ability.card, 0);
    let theirs: Vec<ObjectId> = g.state().opponents(item.controller).flat_map(|opponent| g.permanents_of(opponent)).collect();
    instruction(g, |g| {
        for &permanent in &theirs {
            g.add_effect(item.object, permanent, EffectKind::AddAbility(ability), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], rebuke_their_permanents),
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, deals_damage_to_the_player_who_cast_it),
        sacrifice_and_lose_2,
        "When this permanent deals damage to the player who cast Hellish Rebuke, sacrifice this permanent. You lose 2 life.",
    )],
    ..oracle::HELLISH_REBUKE
};
