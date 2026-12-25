use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Spells with the chosen name enchanted player casts cost {2} more to cast" (CR 601.2f): only the enchanted player's own
/// spells are taxed, never the Aura controller's or another player's, and no ability is (the card prints spells only).
fn tax(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    let Some(chosen) = q.state().chosen_card(q.text_linked(source)) else { return CostDelta::NONE };
    if q.state().obj(source).attached_player != Some(player) || !library::object_has_name(q, spell, chosen) {
        return CostDelta::NONE;
    }
    CostDelta::more(2)
}

/// "Whenever enchanted player casts a spell with the chosen name" (CR 603.2): the spell is the subject of the trigger.
fn enchanted_player_casts_chosen_name(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    let enchanted = q.state().obj(source).attached_player?;
    let chosen = q.state().chosen_card(q.text_linked(source))?;
    if *player == enchanted && library::object_has_name(q, *spell, chosen) {
        Fired::about(Target::Object(*spell))
    } else {
        None
    }
}

const SACRIFICE: Question = Question::new("Silence", "sacrifice this Aura and draw a card?", "", "Sacrifice it", "Keep it");

/// "You may sacrifice this Aura. If you do, draw a card" (CR 603.5, 701.21a, 118.12): nothing is asked once the Aura has left the
/// battlefield (CR 400.7), and no card is drawn unless it was sacrificed.
fn may_sacrifice_this_to_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may_this_card(g, item, Purpose::Ask(&SACRIFICE))? && !g.sacrifice(item.controller, &[item.object]).is_empty() {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "As this Aura enters, choose a card name" (CR 614.12a, 201.4): any name, a land's too.
    enters: Some(effects::as_this_enters_choose_a_card_name),
    cost_changes: &[tax],
    abilities: &[triggered(
        when(EventMask::SPELL_CAST, enchanted_player_casts_chosen_name),
        may_sacrifice_this_to_draw_a_card,
        "Whenever enchanted player casts a spell with the chosen name, you may sacrifice this Aura. If you do, draw a card.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_SILENCE
};
