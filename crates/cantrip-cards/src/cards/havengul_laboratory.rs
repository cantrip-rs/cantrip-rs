use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Investigate" (CR 701.16a): one Clue for its controller.
fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

/// "When the creature put onto the battlefield with Havengul Mystery leaves the battlefield" (CR 603.10a, 607.2c): one the first ability
/// returned, wherever it goes. One that went and came back is a new object (CR 400.7).
fn the_returned_creature_leaves(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if from.is(ZoneKind::Battlefield) && history::put_onto_battlefield_with(q, q.linked_to(asker), 0).contains(old) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_TRANSFORMS,
            effects::return_first_target_to_battlefield,
            "When this land transforms into Havengul Mystery, return target creature card from your graveyard to the battlefield.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, the_returned_creature_leaves),
            effects::transform_self,
            "When the creature put onto the battlefield with Havengul Mystery leaves the battlefield, transform Havengul Mystery.",
        ),
        mana_ability(TAP.and(life(1)), add(Mana::B), "{T}, Pay 1 life: Add {B}."),
    ],
    ..oracle::HAVENGUL_MYSTERY
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{4}, {T}"), investigate, "{4}, {T}: Investigate."),
        triggered(
            triggers::YOUR_END_STEP,
            effects::transform_self,
            "At the beginning of your end step, if you sacrificed three or more Clues this turn, transform Havengul Laboratory.",
        )
        .condition(history::you_sacrificed_three_clues_this_turn),
    ],
    back: Some(&BACK),
    ..oracle::HAVENGUL_LABORATORY
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
