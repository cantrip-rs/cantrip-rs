use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, targets};
use cantrip_oracle as oracle;

/// "Combat damage is dealt to you or a planeswalker you control" (CR 510.2, 603.2c): one trigger for each of them dealt combat damage,
/// however many creatures dealt it (the ruling on this card).
fn combat_damage_to_you_or_your_planeswalker(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    dealt.combat
        && match dealt.target {
            Target::Player(player) => player == me.controller,
            Target::Object(id) => q.chars(id).is(CardType::Planeswalker) && q.controller(id) == me.controller,
            _ => false,
        }
}

/// "Destroy target attacking creature, then put this card on top of your library" (CR 608.2b-c): with the target illegal this card
/// stays in the graveyard. A creature that isn't destroyed changes nothing for this card.
fn destroy_then_put_this_on_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    effects::put_this_on_top_of_library(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_dealt_damage(combat_damage_to_you_or_your_planeswalker),
        destroy_then_put_this_on_top,
        "Whenever combat damage is dealt to you or a planeswalker you control, if this card is in your graveyard, destroy target attacking creature, then put this card on top of your library.",
    )
    .condition(graveyards::this_card_is_in_your_graveyard)
    .functions_in(IN_A_GRAVEYARD)
    .targets(&[targets::ATTACKING_CREATURE])],
    ..oracle::VENGEFUL_PHARAOH
};
