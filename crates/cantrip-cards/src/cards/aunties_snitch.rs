use cantrip_api::*;
use cantrip_mechanics::{effects, lands, prowl};
use cantrip_oracle as oracle;

/// "Whenever a Goblin or Rogue you control deals combat damage to a player" (CR 603.2, 120.3): its controller and creature types
/// as it dealt the damage, the types words of this card's text (CR 612.2). Each deals its own damage, so each triggers this.
fn a_goblin_or_rogue_you_control_hits_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let d = DamageDealt::of(event).filter(|d| d.combat && d.amount > 0 && d.controller == me.controller)?;
    let source = d.chars(q);
    let is = |s: Subtype| source.has_subtype(lands::word(q, me.source, lands::sub(s)));
    if matches!(d.target, Target::Player(_)) && (is(Subtype::Goblin) || is(Subtype::Rogue)) { Fired::about(Target::Object(d.source)) } else { None }
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    ways: &[prowl::way(mana("{1}{B}"), "Prowl {1}{B}")],
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, a_goblin_or_rogue_you_control_hits_a_player),
            effects::may_return_this_card_to_hand,
            "Whenever a Goblin or Rogue you control deals combat damage to a player, if this card is in your graveyard, you may return this card to your hand.",
        )
        // "If this card is in your graveyard" (CR 603.4, 113.6b): it triggers only there, and finds the card there or does nothing.
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::AUNTIES_SNITCH
};
