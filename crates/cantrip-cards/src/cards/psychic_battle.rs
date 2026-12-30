use cantrip_api::*;
use cantrip_mechanics::parley;
use cantrip_oracle as oracle;

const NAME: &str = "Psychic Battle";

/// "Whenever a player chooses one or more targets" (CR 601.2c, 602.2b, 603.3d, 115.7d), all those of one spell or ability at once. What
/// becomes a target with nobody choosing it - a copy's kept one, one changed to the object an effect names - is none. "Changing targets
/// this way doesn't trigger abilities of permanents named Psychic Battle": what one of these abilities is resolving chooses.
fn targets_are_chosen(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::BecameTarget { by, ability, serial, chosen: true, .. } = *event else { return None };
    let this_way = resolving_item(q.state()).is_some_and(|item| item.kind != StackKind::Spell && q.card(item.ability.card).name == NAME);
    if this_way && q.chars(me.source).is_named(NAME) {
        return None;
    }
    let subject = if ability { Target::Ability(serial) } else { Target::Object(by) };
    Some(Fired { subject, data: [0, serial] })
}

/// "Each player reveals the top card of their library. The player who reveals the card with the greatest mana value may change the target
/// or targets. If two or more cards are tied for greatest, the target or targets remain unchanged." (CR 701.20a, 115.7d): a player with
/// no library reveals nothing to compare; each target may be kept or changed, for another legal one.
fn battle(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let revealed: Vec<(PlayerId, u32)> = parley::reveal_top_cards(g).into_iter().map(|card| (g.obj(card).owner, g.mana_value(card))).collect();
    g.end_sentence();
    let Some(greatest) = revealed.iter().map(|&(_, value)| value).max() else { return Ok(()) };
    let mut first = revealed.iter().filter(|&&(_, value)| value == greatest);
    match (first.next(), first.next()) {
        (Some(&(player, _)), None) => g.choose_new_targets(item.subject, player),
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, targets_are_chosen),
        battle,
        "Whenever a player chooses one or more targets, each player reveals the top card of their library. The player who reveals the card with the greatest mana value may change the target or targets. If two or more cards are tied for greatest, the target or targets remain unchanged. Changing targets this way doesn't trigger abilities of permanents named Psychic Battle.",
    )
    .once_per_batch()
    .batch_by_data()],
    ..oracle::PSYCHIC_BATTLE
};
