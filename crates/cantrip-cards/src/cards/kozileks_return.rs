use cantrip_api::*;
use cantrip_mechanics::{devoid, effects};
use cantrip_oracle as oracle;

const EXILE_THIS: Question = Question::new("ExileThis", "exile {subject} from your graveyard?", "If you do, it deals 5 damage to each creature", "Exile it", "Don't exile it");

/// "Whenever you cast an Eldrazi creature spell with mana value 7 or greater" (CR 603.2, 202.3e: an {X} counts as chosen).
fn you_cast_a_big_eldrazi_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.mana_value(*spell) >= 7 => {
            let c = q.chars(*spell);
            if c.is(CardType::Creature) && c.has_subtype(q.words(me.source).subtype(Subtype::Eldrazi)) { Fired::PLAIN } else { None }
        }
        _ => None,
    }
}

fn deals_2_damage_to_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, 2);
    Ok(())
}

/// "You may exile this card from your graveyard. If you do, this card deals 5 damage to each creature" (CR 608.2d, 118.12): one ability,
/// asked as it resolves and only while the card is still there (CR 400.7); the damage follows at once.
fn may_exile_this_for_5_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may_this_card(g, item, Purpose::Ask(&EXILE_THIS))? {
        g.exile(item.object);
        g.end_sentence();
        effects::damage_each_creature(g, item, 5);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[], deals_2_damage_to_each_creature),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_big_eldrazi_creature),
        may_exile_this_for_5_damage,
        "Whenever you cast an Eldrazi creature spell with mana value 7 or greater, you may exile this card from your graveyard. If you do, this card deals 5 damage to each creature.",
    )
    // It exiles this card from the graveyard, so it functions only there (CR 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::KOZILEKS_RETURN
};
