use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

const SACRIFICE: Question = Question::new("Sacrifice", "sacrifice the creature that dealt the damage?", "When you do, draw a card or create a Treasure token", "Sacrifice it", "Don't");

/// "Whenever a Goblin or Orc you control deals combat damage to a player" (CR 510.2, 603.2): one trigger for each of them, about the
/// creature. The types are words of this card's text (CR 612.2).
fn a_goblin_or_orc_deals_combat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let words = q.words(me.source);
    triggers::creature_you_control_deals_combat_damage_to_player_about_it(q, me, event).filter(|fired| {
        fired.subject.object().is_some_and(|creature| {
            let creature = q.chars(creature);
            creature.has_subtype(words.subtype(Subtype::Goblin)) || creature.has_subtype(words.subtype(Subtype::Orc))
        })
    })
}

/// "You may sacrifice it. When you do, choose one" (CR 603.12): only while it is still on the battlefield under your control; the mode is
/// chosen as the reflexive ability goes on the stack.
fn may_sacrifice_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(creature) = item.subject.object().filter(|&creature| targets::permanent(g, creature) && g.can_sacrifice(you, creature)) else { return Ok(()) };
    if effects::ask_may(g, you, item.object, Purpose::Ask(&SACRIFICE))? && !g.sacrifice(you, &[creature]).is_empty() {
        g.reflexive_trigger(item.object, you, AbilityRef::delayed(item.ability.card, 0), Target::None);
    }
    Ok(())
}

static MODES: ModalDef = modes(&[mode(|g, item| effects::draw(g, item, 1), "Draw a card."), mode(tokens::create_a_treasure, "Create a Treasure token.")]);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, a_goblin_or_orc_deals_combat_damage),
        may_sacrifice_it,
        "Whenever a Goblin or Orc you control deals combat damage to a player, you may sacrifice it. When you do, choose one \u{2014}\n\u{2022} Draw a card.\n\u{2022} Create a Treasure token.",
    )],
    delayed: &[modal_delayed_trigger(&MODES, "When you do, choose one \u{2014}\n\u{2022} Draw a card.\n\u{2022} Create a Treasure token.")],
    ..oracle::GORBAG_OF_MINAS_MORGUL
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
