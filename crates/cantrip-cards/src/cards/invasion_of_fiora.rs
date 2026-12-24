use cantrip_api::*;
use cantrip_mechanics::history::last_turn_of;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Destroy all [legendary or nonlegendary] creatures." (CR 701.8a, 205.4): all at once.
fn destroy_creatures(g: &mut dyn Game, legendary: bool) {
    let creatures: Vec<ObjectId> =
        effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).supertypes.legendary == legendary).collect();
    g.destroy_all(&creatures);
}

static MODES: ModalDef = modes(&[
    mode(|g, _| { destroy_creatures(g, true); Ok(()) }, "Destroy all legendary creatures."),
    mode(|g, _| { destroy_creatures(g, false); Ok(()) }, "Destroy all nonlegendary creatures."),
])
.choose(1, 2);

/// "Remove all counters from up to one target permanent." (CR 122.1)
fn remove_its_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    effects::remove_all_counters(g, permanent);
    Ok(())
}

/// "If you haven't been dealt combat damage since your last turn" (CR 603.4, 120.3): in no turn after the last one you took; in no
/// turn at all, if this is your first. The intervening "if" is asked as the upkeep begins and again as this resolves.
fn no_combat_damage_since_your_last_turn(q: &dyn Query, me: &Asker) -> bool {
    let last = last_turn_of(q, me.controller).first().map_or(0, |record| record.turn);
    !q.history().all().iter().filter(|record| record.turn > last).filter_map(|record| history::DamageDealt::of(&record.event)).any(|damage| {
        damage.combat && damage.amount > 0 && damage.target == Target::Player(me.controller)
    })
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, remove_its_counters, "Whenever Marchesa attacks, remove all counters from up to one target permanent.")
            .targets(&[targets::PERMANENT.between(0, 1)]),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::draw_a_card_and_lose_1_life,
            "At the beginning of your upkeep, if you haven't been dealt combat damage since your last turn, you draw a card and you lose 1 life.",
        )
        .condition(no_combat_damage_since_your_last_turn),
    ],
    ..oracle::MARCHESA_RESOLUTE_MONARCH
};

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODES,
        "When this Siege enters, choose one or both \u{2014}\n\u{2022} Destroy all legendary creatures.\n\u{2022} Destroy all nonlegendary creatures.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_FIORA
};
