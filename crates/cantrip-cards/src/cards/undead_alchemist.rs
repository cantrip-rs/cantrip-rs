use cantrip_api::*;
use cantrip_mechanics::{replacements, tokens, triggers};
use cantrip_oracle as oracle;

/// "If a Zombie you control would deal combat damage to a player" (CR 510.2, 614.1a): "Zombie" read through this card's words
/// (CR 612.2). Damage of nothing is none, so a second Alchemist has nothing left to replace (the ruling).
fn a_zombie_of_yours_deals_combat_damage_to_a_player(q: &dyn Query, asker: &Asker, p: &Proposal) -> bool {
    let Proposal::Damage(d) = p else { return false };
    d.combat
        && d.amount > 0
        && d.target.player().is_some()
        && q.controller(d.source) == asker.controller
        && q.chars(d.source).has_subtype(q.words(asker.source).subtype(Subtype::Zombie))
}

/// "... instead that player mills that many cards" (CR 614.1a, 614.6): no damage is dealt, so there is no lifelink and no damage
/// trigger.
fn mill_that_many(_: &mut dyn Game, _: &Asker, damage: &[Replaced]) -> Vec<Together> {
    damage
        .iter()
        .filter_map(|r| {
            let Proposal::Damage(d) = r.before else { return None };
            Some(Together::Mill { player: d.target.player()?, count: d.amount })
        })
        .collect()
}

/// "A creature card is put into an opponent's graveyard from their library" (CR 603.2, 603.6): each card is its own trigger,
/// whatever put it there.
fn a_creature_card_reaches_an_opponents_graveyard_from_their_library(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { from, .. } = event else { return None };
    if from.is(ZoneKind::Library) { triggers::creature_card_put_into_an_opponents_graveyard(q, me, event) } else { None }
}

/// "Exile that card and create a 2/2 black Zombie creature token." (CR 400.7): a card no longer there is not exiled, and the token
/// is created all the same (the ruling).
fn exile_it_and_create_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = item.subject.object() {
        g.exile_all(&[card]);
    }
    tokens::create_zombies::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        a_zombie_of_yours_deals_combat_damage_to_a_player,
        replacements::damage_is_not_dealt,
        "makes that player mill that many cards instead",
    )
    .then(mill_that_many)],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_creature_card_reaches_an_opponents_graveyard_from_their_library),
        exile_it_and_create_a_zombie,
        "Whenever a creature card is put into an opponent's graveyard from their library, exile that card and create a 2/2 black Zombie creature token.",
    )],
    ..oracle::UNDEAD_ALCHEMIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
