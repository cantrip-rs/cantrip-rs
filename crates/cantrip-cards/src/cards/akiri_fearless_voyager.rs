use cantrip_api::*;
use cantrip_mechanics::attach::is_equipped;
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

/// "Whenever you attack a player with one or more equipped creatures" (CR 508.1m, 603.2c): each equipped creature declared
/// at a player (not a planeswalker or battle, the 2023-07-28 ruling), batched by the player attacked, so one draw for each.
fn you_attack_a_player_with_an_equipped_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(player), .. }
            if q.controller(*attacker) == me.controller && is_equipped(q, *attacker) =>
        {
            Some(Fired { subject: Target::Player(*player), data: [0, player.0 as u32] })
        }
        _ => None,
    }
}

/// "You may unattach an Equipment from a creature you control. If you do, tap that creature and it gains indestructible until
/// end of turn." (CR 701.3d, 608.2d): the Equipment, whoever controls it, is chosen as this resolves.
fn unattach_to_protect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let equipped: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            g.chars(id).has_subtype(Subtype::Equipment)
                && g.attached_to(id).is_some_and(|host| g.chars(host).is(CardType::Creature) && g.controller(host) == you)
        })
        .collect();
    let chosen = choose::select(g, you, item.object, Purpose::Choose, equipped, select::cards(select::up_to(1)))?;
    let Some(&equipment) = chosen.first() else { return Ok(()) };
    let Some(creature) = g.attached_to(equipment) else { return Ok(()) };
    g.unattach(equipment);
    g.end_sentence();
    g.tap(creature);
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Indestructible);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, you_attack_a_player_with_an_equipped_creature),
            |g, item| effects::draw(g, item, 1),
            "Whenever you attack a player with one or more equipped creatures, draw a card.",
        )
        .once_per_batch()
        .batch_by_data(),
        ability(
            cost("{W}"),
            unattach_to_protect,
            "{W}: You may unattach an Equipment from a creature you control. If you do, tap that creature and it gains indestructible until end of turn.",
        ),
    ],
    ..oracle::AKIRI_FEARLESS_VOYAGER
};
