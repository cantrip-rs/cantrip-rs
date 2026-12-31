use cantrip_api::*;
use cantrip_mechanics::{history, library::exile_your_top_card_with_this, raid, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control that entered this turn attacks" (CR 508.3a): it entered the battlefield this turn, under
/// whoever's control, and you control it as it is declared as an attacker.
fn creature_that_entered_this_turn_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, .. } = event else { return None };
    if history::entered_this_turn(q.history(), *attacker) { triggers::creature_you_control_attacks(q, me, event) } else { None }
}

/// "You may play cards exiled with this enchantment as long as you attacked this turn": judged as the card would be played, in
/// any turn (CR 611.3a), whenever in it you attacked and whenever the card was exiled.
fn allows(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && raid::you_attacked_this_turn(q, asker) && q.exiled_with(q.linked_to(asker)).contains(&card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, creature_that_entered_this_turn_attacks),
        exile_your_top_card_with_this,
        "Whenever a creature you control that entered this turn attacks, exile the top card of your library.",
    )],
    exile_casts: &[ExileCast {
        text: "You may play cards exiled with this enchantment as long as you attacked this turn.",
        from: ZoneKind::Exile,
        allows,
        additional: Cost::NONE,
        any_type: false,
        any_color: false,
        snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::PICK_UP_THE_PACE
};
