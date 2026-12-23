use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_mechanics::effects;
use cantrip_mechanics::library::rest_to_bottom_in_random_order;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::top_of_library;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Reveal the top X cards of your library. You may put any number of Aura cards with mana value X or less from among them onto
/// the battlefield. Then put all cards revealed this way that weren't put onto the battlefield on the bottom of your library in a
/// random order." (CR 401.4, 701.20a). X is this creature's X, as it entered. The Auras enter together, and what each enchants is
/// chosen as they enter (CR 303.4f), so none of them can enchant another of them.
fn reveal_x_and_put_auras_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let x = g.obj(item.object).x as usize;
    let looked = top_of_library(g, player, x);
    if looked.is_empty() {
        return Ok(());
    }
    g.reveal(player, &looked);
    let rule = Selection::new(select::ANY_NUMBER).with(select::subtype_card(g.words(item.object).subtype(Subtype::Aura))).with(select::mana_value_at_most(x as u32))
        .called("Aura with mana value X or less");
    let chosen = choose::select(g, player, item.object, Purpose::PutOntoBattlefield, looked.clone(), rule)?;
    let entering: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|aura| (aura, player)).collect();
    if !entering.is_empty() {
        g.put_all_onto_battlefield(&entering)?;
    }
    rest_to_bottom_in_random_order(g, player, &looked);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_x_counters::<{ CounterKind::PlusOne as usize }>),
    abilities: &[triggered(
        THIS_ENTERS,
        reveal_x_and_put_auras_onto_the_battlefield,
        "When this creature enters, reveal the top X cards of your library. You may put any number of Aura cards with mana value X or less from among them onto the battlefield. Then put all cards revealed this way that weren't put onto the battlefield on the bottom of your library in a random order.",
    )],
    ..oracle::KNICKKNACK_OUPHE
};
