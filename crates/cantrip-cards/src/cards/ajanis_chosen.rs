use cantrip_api::*;
use cantrip_mechanics::{attach, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever an enchantment you control enters, create a 2/2 white Cat creature token. If that enchantment is an Aura, you may
/// attach it to the token." (CR 603.6a, 701.7, 701.3a): the entering enchantment is what the trigger is about. The token is made
/// first. The question is asked only if the enchantment is still an Aura that can enchant the token: an Aura that can't legally
/// enchant it stays where it is (CR 701.3b). Of several tokens a replacement effect made of it, the controller chooses which one
/// (`attach::the_token_to_equip`).
fn cat_then_may_attach_an_aura_to_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &tokens::CAT_2_2, 1)?;
    g.end_sentence();
    let Target::Object(that) = item.subject else { return Ok(()) };
    if !g.chars(that).has_subtype(Subtype::Aura) {
        return Ok(());
    }
    let hosts: Vec<ObjectId> = made.into_iter().filter(|&token| g.can_attach(that, token)).collect();
    let Some(token) = attach::the_token_to_equip(g, item, that, &hosts)? else { return Ok(()) };
    attach::may_attach_to(g, item.controller, that, token, Purpose::Attach)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        cat_then_may_attach_an_aura_to_it,
        "Whenever an enchantment you control enters, create a 2/2 white Cat creature token. If that enchantment is an Aura, you may attach it to the token.",
    )],
    ..oracle::AJANIS_CHOSEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::CAT_2_2];
