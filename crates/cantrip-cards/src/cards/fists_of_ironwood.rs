use cantrip_api::*;
use cantrip_mechanics::{attach, statics::have_trample, targets, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this Aura enters, create two 1/1 green Saproling creature tokens" (CR 111.1, 603.6a), with the words of its text (CR 612.2a).
fn create_two_saprolings(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let token = g.card_id(&tokens::SAPROLING);
    g.create_tokens_worded(&[(token, item.controller); 2], false, None, g.words(item.object))?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_ENTERS, create_two_saprolings, "When this Aura enters, create two 1/1 green Saproling creature tokens.")],
    statics: &[static_ability(Layer::Ability, attach::attached_object, have_trample, "Enchanted creature has trample.")],
    ..oracle::FISTS_OF_IRONWOOD
};
