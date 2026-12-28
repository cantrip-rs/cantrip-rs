use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "It deals X damage to defending player, where X is the number of cards in their hand." (CR 508.5, 608.2h): the player the
/// creature's attack is against (a planeswalker's controller), the hand counted as the ability resolves. The creature is the
/// source.
fn damage_to_defending_player_for_their_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = g.defending_player(item.object) {
        let x = g.state().zone(Zone::hand(player)).len() as u32;
        g.damage(item.object, Target::Player(player), x);
    }
    Ok(())
}

/// "When this Aura is put into your graveyard from the battlefield" (CR 603.6c, 603.10a, 400.3): the graveyard of its
/// controller, who is then its owner; an Aura goes to its owner's graveyard.
fn this_is_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::dying_into_your_graveyard(q, me, event, |_, old| old == me.source)?;
    Fired::PLAIN
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(
        triggers::THIS_ATTACKS,
        damage_to_defending_player_for_their_hand,
        "Whenever this creature attacks, it deals X damage to defending player, where X is the number of cards in their hand.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_is_put_into_your_graveyard),
        effects::return_what_it_became_to_hand,
        "When this Aura is put into your graveyard from the battlefield, return it to your hand.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"Whenever this creature attacks, it deals X damage to defending player, where X is the number of cards in their hand.\"",
    )],
    ..oracle::UNQUENCHABLE_FURY
};
