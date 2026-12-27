use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature deals combat damage to its owner" (CR 510.2, 603.2, 108.3, 120.8): one trigger for each creature, whichever
/// player controls it, that deals combat damage above zero to the player who owns that creature. The damaged player is the
/// creature's owner, and the creature's controller is not what matters.
fn creature_deals_combat_damage_to_its_owner(q: &dyn Query, _source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: from, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && q.chars(*from).is(CardType::Creature) && q.obj(*from).owner == *p =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Untap The Beast and draw a card." (CR 701.26b, 121.1): the untap is of the ability's source, and the draw is for its controller.
fn untap_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.untap(item.object);
    effects::draw(g, item, 1)
}

/// The cast trigger goes on the stack above the spell and its target is chosen then (CR 601.2i, 603.2).
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped_with_counters::<{ CounterKind::Stun as usize }, 6>),
    abilities: &[
        triggered(
            when_this_spell_is_cast(triggers::cast_this_spell),
            effects::gain_control_untap_and_give_keywords_until_end_of_turn::<{ Keywords::of(&[Keyword::Menace, Keyword::Haste]).0 }>,
            "When you cast this spell, gain control of target creature until end of turn. Untap it. It gains menace and haste until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            when(EventMask::DAMAGE, creature_deals_combat_damage_to_its_owner),
            untap_and_draw,
            "Whenever a creature deals combat damage to its owner, untap The Beast and draw a card.",
        ),
    ],
    ..oracle::THE_BEAST_DEATHLESS_PRINCE
};
