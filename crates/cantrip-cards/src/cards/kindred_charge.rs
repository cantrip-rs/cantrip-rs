use cantrip_api::*;
use cantrip_mechanics::{chosen_type, copy, delayed};
use cantrip_oracle as oracle;

/// "Choose a creature type. For each creature you control of the chosen type, create a token that's a copy of that creature. Those tokens
/// gain haste. Exile them at the beginning of the next end step." (CR 608.2d, 707.2): chosen as the spell resolves, and the tokens enter
/// together.
fn charge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen = chosen_type::creature_type_now(g, you, item.object)?;
    let mut kindred = g.permanents_of(you);
    kindred.retain(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).has_subtype(chosen));
    let copies: Vec<(Copiable, PlayerId)> = kindred.into_iter().map(|id| (g.copiable_values(id), you)).collect();
    copy::create_token_copies_with_haste_exiled_at_end_step(g, item, &copies, 0)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], charge),
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile them at the beginning of the next end step.")],
    ..oracle::KINDRED_CHARGE
};
