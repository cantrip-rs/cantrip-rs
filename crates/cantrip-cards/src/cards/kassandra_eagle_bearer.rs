use cantrip_api::*;
use cantrip_mechanics::library::{object_has_name, search_with};
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{attach, effects, triggers};
use cantrip_oracle as oracle;

/// "Search your graveyard, hand, and library for a card named The Spear of Leonidas, put it onto the battlefield, then shuffle"
/// (CR 701.23, 701.24): one search of the three zones. A card of the name in the graveyard, a public zone, has to be found if no
/// other is (CR 701.23b); with none there the search may find nothing.
fn search_for_the_spear(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let spear = g.card_id(&super::the_spear_of_leonidas::CARD);
    let in_graveyard = g.state().zone(Zone::graveyard(you)).iter().any(|&card| object_has_name(g, card, spear));
    let count = if in_graveyard { select::as_many_as_can(1) } else { select::up_to(1) };
    let rule = Selection::new(count).with(select::named(spear));
    let found = search_with(g, you, you, item.object, SearchDestination::Battlefield, rule, &[Zone::graveyard(you), Zone::hand(you)])?;
    if !found.is_empty() {
        g.put_all_onto_battlefield(&found.iter().map(|&card| (card, you)).collect::<Vec<_>>())?;
    }
    g.end_sentence();
    g.shuffle(you);
    Ok(())
}

/// "Whenever a creature you control with a legendary Equipment attached to it deals combat damage to a player" (CR 510.2, 301.5):
/// whoever controls the Equipment, read as the damage is dealt.
fn creature_with_a_legendary_equipment_deals_combat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)?;
    let Event::Damage { source: creature, .. } = event else { return None };
    attach::equipment_attached_to(q, *creature).into_iter().any(|id| q.chars(id).supertypes.legendary).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search_for_the_spear,
            "When Kassandra enters, search your graveyard, hand, and library for a card named The Spear of Leonidas, put it onto the battlefield, then shuffle.",
        ),
        triggered(
            when_asked(EventMask::DAMAGE, creature_with_a_legendary_equipment_deals_combat_damage),
            |g, item| effects::draw(g, item, 1),
            "Whenever a creature you control with a legendary Equipment attached to it deals combat damage to a player, draw a card.",
        ),
    ],
    ..oracle::KASSANDRA_EAGLE_BEARER
};
