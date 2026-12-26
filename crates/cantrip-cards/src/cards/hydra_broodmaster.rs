use cantrip_api::*;
use cantrip_mechanics::{monstrosity, tokens, triggers};
use cantrip_oracle as oracle;

/// The X/X green Hydra creature token (CR 111.4), 0/0 as defined; its size is given as it is made with `create_sized`.
static HYDRA: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Hydra)
};

/// "Create X X/X green Hydra creature tokens" (CR 111.1, 701.37c): X is that of the monstrosity that made it monstrous, whatever has
/// become of its counters or of it since.
fn create_x_hydras(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.data[0];
    tokens::create_sized(g, item.object, item.controller, &HYDRA, (x as i32, x as i32), x)?;
    Ok(())
}

const MONSTROSITY: &str = "{X}{X}{G}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)";
const TRIGGER: &str = "When this creature becomes monstrous, create X X/X green Hydra creature tokens.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{X}{X}{G}"), monstrosity::monstrosity_x_of_this, MONSTROSITY),
        triggered(triggers::THIS_BECOMES_MONSTROUS, create_x_hydras, TRIGGER),
    ],
    ..oracle::HYDRA_BROODMASTER
};

pub static EXTRA: &[&CardDef] = &[&HYDRA];
