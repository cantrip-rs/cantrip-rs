use cantrip_api::*;
use cantrip_mechanics::{entwine, tokens};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_4_4, &tokens::INSECT];

/// "Create a 5/5 green Beast creature token" (CR 111.1): one 4/4 green Beast sized to 5/5 under the spell's controller.
fn create_a_5_5_beast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_sized(g, item.object, item.controller, &tokens::BEAST_4_4, (5, 5), 1)?;
    Ok(())
}

/// Each mode is chosen on its own (CR 700.2); neither has a target. Entwined, the Beast comes first (CR 702.42b).
static MODAL: ModalDef = entwine::modal(&[
    mode(create_a_5_5_beast, "Create a 5/5 green Beast creature token."),
    mode(tokens::create_insects::<5>, "Create five 1/1 green Insect creature tokens."),
]);

/// "Entwine {G}{G}{G}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{G}{G}{G}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {G}{G}{G} (choose both)"],
    ..oracle::ONE_DOZEN_EYES
};
