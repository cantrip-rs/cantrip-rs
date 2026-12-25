use cantrip_api::*;
use cantrip_mechanics::targets::is_wolf_or_werewolf;
use cantrip_mechanics::{choose, effects, pump, select, targets, trample_until_end_of_turn, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Wolf or Werewolf you control deals combat damage to a player" (CR 510.2, 603.2): one trigger for each such creature,
/// one that is both a Wolf and a Werewolf once (the ruling).
fn wolf_or_werewolf_deals_combat_damage_to_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, .. } if is_wolf_or_werewolf(q, me.source, *source) => {
            triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
        }
        _ => None,
    }
}

/// The draw ability both faces print.
const DRAW: AbilityDef = triggered(
    when_asked(EventMask::DAMAGE, wolf_or_werewolf_deals_combat_damage_to_a_player),
    effects::draw_a_card,
    "Whenever a Wolf or Werewolf you control deals combat damage to a player, draw a card.",
);

/// "If you control three or more Wolves and/or Werewolves" (CR 603.4): permanents with either type, each counted once.
fn you_control_three_wolves_or_werewolves(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().filter(|&id| is_wolf_or_werewolf(q, asker.source, id)).nth(2).is_some()
}

/// "It becomes night. Then transform any number of Human Werewolves you control." (CR 732.1, 701.27a, 608.2c): night comes first and
/// turns over every daybound permanent (CR 702.145c), so the Human Werewolves are read after it: those still on a front face
/// that is one, older ones without daybound. The chosen ones turn over in the order their controller gives where their
/// timestamps matter (CR 613.7m).
fn night_then_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.become_night()?;
    g.end_sentence();
    let words = g.words(item.object);
    let (human, werewolf) = (words.subtype(Subtype::Human), words.subtype(Subtype::Werewolf));
    let candidates: Vec<ObjectId> = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.has_subtype(human) && chars.has_subtype(werewolf)
        })
        .collect();
    let chosen = choose::select(g, you, item.object, Purpose::Choose, candidates, select::cards(select::ANY_NUMBER).called("Human Werewolf to transform"))?;
    for permanent in g.timestamp_order(&chosen, NewTimestamp::Transformed)? {
        g.transform(permanent)?;
    }
    Ok(())
}

/// "Target Wolf or Werewolf you control gets +X/+0 and gains trample until end of turn." (CR 107.3a, 611.2a), X what was paid: one
/// effect of two parts.
fn boost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        pump(g, item.object, creature, item.x as i32, 0);
        trample_until_end_of_turn(g, item.object, creature);
    });
    Ok(())
}

/// The nightbound face, Tovolar, the Midnight Scourge.
pub static BACK: CardDef = CardDef {
    abilities: &[
        DRAW,
        ability(cost("{X}{R}{G}"), boost, "{X}{R}{G}: Target Wolf or Werewolf you control gets +X/+0 and gains trample until end of turn.")
            .targets(&[targets::WOLF_OR_WEREWOLF_YOU_CONTROL]),
    ],
    ..oracle::TOVOLAR_THE_MIDNIGHT_SCOURGE
};

/// The daybound face, Tovolar, Dire Overlord.
pub static CARD: CardDef = CardDef {
    abilities: &[
        DRAW,
        triggered(
            triggers::YOUR_UPKEEP,
            night_then_transform,
            "At the beginning of your upkeep, if you control three or more Wolves and/or Werewolves, it becomes night. Then transform any number of Human Werewolves you control.",
        )
        .condition(you_control_three_wolves_or_werewolves),
    ],
    back: Some(&BACK),
    ..oracle::TOVOLAR_DIRE_OVERLORD
};
