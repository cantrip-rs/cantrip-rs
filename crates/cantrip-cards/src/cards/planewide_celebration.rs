use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// The 2/2 Citizen creature token that's all colors (CR 105.2, 111.3).
static CITIZEN: CardDef = CardDef {
    colors: Some(ColorSet(0b11111)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Citizen)
};

fn create_a_citizen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CITIZEN, 1)?;
    Ok(())
}

/// "Choose four. You may choose the same mode more than once." (CR 700.2, 700.2d): each choice an instance of its own with
/// its own target, performed in printed order as the spell resolves.
static MODAL: ModalDef = modes(&[
    mode(create_a_citizen, "Create a 2/2 Citizen creature token that's all colors."),
    mode(effects::return_first_target_to_hand, "Return target permanent card from your graveyard to your hand.")
        .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD]),
    mode(effects::proliferate, "Proliferate."),
    mode(|g, item| effects::gain_life(g, item, 4), "You gain 4 life."),
])
.choose(4, 4)
.repeat();

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::PLANEWIDE_CELEBRATION };

pub static EXTRA: &[&CardDef] = &[&CITIZEN];
