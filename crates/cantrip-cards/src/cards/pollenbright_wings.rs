use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics::have_flying, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever enchanted creature deals combat damage to a player, create that many 1/1 green Saproling creature tokens"
/// (CR 111.1, 603.2), with the words of the Aura's text (CR 612.2a). The Aura's controller creates the tokens; the count is the damage
/// the trigger's event dealt.
fn create_that_many_saprolings(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let saprolings = vec![(g.card_id(&tokens::SAPROLING), item.controller); item.matched_damage_amount() as usize];
    g.create_tokens_worded(&saprolings, false, None, g.words(item.object))?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ENCHANTED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
        create_that_many_saprolings,
        "Whenever enchanted creature deals combat damage to a player, create that many 1/1 green Saproling creature tokens.",
    )
    .damage_amount()],
    statics: &[static_ability(Layer::Ability, attached_object, have_flying, "Enchanted creature has flying.")],
    ..oracle::POLLENBRIGHT_WINGS
};
