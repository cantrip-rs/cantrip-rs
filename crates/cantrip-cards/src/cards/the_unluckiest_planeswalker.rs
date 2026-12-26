use cantrip_api::*;
use cantrip_mechanics::{choose, choose_color_for, tokens};
use cantrip_oracle as oracle;

/// "Add one mana of any color. When you spend this mana to cast an Aura spell this turn, ..." (CR 106.1, 603.7a): a loyalty ability is no
/// mana ability (CR 605.1a), so the mana is added as it resolves, and the delayed ability waits for that mana alone.
fn add_mana_for_an_aura(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color_for(g, item.controller, item.object, ColorUse::AddMana)?;
    g.add_mana_when_spent_this_turn(item.controller, color.mana(), 1, item.object, AbilityRef::delayed(item.ability.card, 0));
    Ok(())
}

fn spent_on_an_aura(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, .. } if q.chars(spell).has_subtype(q.words(me.source).subtype(Subtype::Aura)) => Fired::PLAIN,
        _ => None,
    }
}

/// "Discard your hand, then draw cards equal to twice the number of Auras you control. For each Aura attached to you, attach it to an
/// opponent of your choice" (CR 608.2c-d, 701.3): the Auras are counted once the hand is discarded, and only opponents an Aura can enchant
/// are offered for it. Those attached to you may be anyone's. All the choices are made first, then all of them move at once, those that go
/// to one player in the order of their new timestamps (CR 613.7m).
fn discard_draw_and_pass_the_auras_on(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let aura = g.words(item.object).subtype(Subtype::Aura);
    g.discard_hand(you);
    let yours = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).has_subtype(aura)).count() as u32;
    g.draw(you, 2 * yours);
    let on_you: Vec<ObjectId> = {
        let state = g.state();
        state.battlefield().iter().copied().filter(|&id| state.obj(id).attached_player == Some(you) && g.chars(id).has_subtype(aura)).collect()
    };
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let mut chosen: Vec<(ObjectId, PlayerId)> = Vec::new();
    for id in on_you {
        let able = opponents.iter().copied().filter(|&player| g.can_attach_to_player(id, player)).collect();
        if let Some(player) = choose::player_about(g, you, item.object, able, "gets this Aura attached to them", id)? {
            chosen.push((id, player));
        }
    }
    let mut moves: Vec<(ObjectId, PlayerId)> = Vec::new();
    for &player in &opponents {
        let to_them: Vec<ObjectId> = chosen.iter().filter(|&&(_, p)| p == player).map(|&(id, _)| id).collect();
        moves.extend(g.timestamp_order(&to_them, NewTimestamp::AttachedToPlayer(player))?.into_iter().map(|id| (id, player)));
    }
    for (id, player) in moves {
        g.attach_to_player(id, player);
    }
    Ok(())
}

// "Rulebreaker — A deck with this commander can have ..." and "can be your commander" are deck-construction rules (CR 903.5): no ability
// of a game under way, and no line of code here.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            add_mana_for_an_aura,
            "+1: Add one mana of any color. When you spend this mana to cast an Aura spell this turn, create a 1/1 red Gremlin creature token.",
        ),
        ability(
            loyalty(-3),
            discard_draw_and_pass_the_auras_on,
            "\u{2212}3: Discard your hand, then draw cards equal to twice the number of Auras you control. For each Aura attached to you, attach it to an opponent of your choice.",
        ),
    ],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, spent_on_an_aura),
        tokens::create_a_gremlin,
        "When you spend this mana to cast an Aura spell this turn, create a 1/1 red Gremlin creature token.",
    )],
    ..oracle::THE_UNLUCKIEST_PLANESWALKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::GREMLIN];
