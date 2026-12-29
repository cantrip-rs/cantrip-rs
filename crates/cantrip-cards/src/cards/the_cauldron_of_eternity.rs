use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, effects, library, targets, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast for each creature card in your graveyard" (CR 601.2f, 118.7a).
fn two_less_per_creature_card_in_your_graveyard(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(2 * creature_cards_in_graveyard(q, player) as u32)
}

/// "Whenever a creature you control dies" (CR 700.4, 603.10a), the ability about the creature that died.
fn a_creature_you_control_dies_about_it(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, .. } = event else { return None };
    triggers::creature_you_control_dies(q, me, event)?;
    Fired::about(Target::Object(*old))
}

/// "Put it on the bottom of its owner's library" (CR 400.7e): the card the creature became, if it is still in the graveyard.
fn put_it_on_the_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(died) = item.subject else { return Ok(()) };
    library::put_what_it_became_into_library(g, item.object, died, LibraryPlace::Bottom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[two_less_per_creature_card_in_your_graveyard],
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_creature_you_control_dies_about_it),
            put_it_on_the_bottom,
            "Whenever a creature you control dies, put it on the bottom of its owner's library.",
        ),
        ability(
            cost("{2}{B}, {T}").and(life(2)),
            effects::return_first_target_to_battlefield,
            "{2}{B}, {T}, Pay 2 life: Return target creature card from your graveyard to the battlefield. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])
        .sorcery_speed(),
    ],
    ..oracle::THE_CAULDRON_OF_ETERNITY
};
