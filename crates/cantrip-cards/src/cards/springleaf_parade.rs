use cantrip_api::*;
use cantrip_mechanics::statics::{has_delayed_ability, your_creature_tokens};
use cantrip_mechanics::tokens::{self, SHAPESHIFTER};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this enchantment enters, create X 1/1 colorless Shapeshifter creature tokens with changeling": the X it was cast with
/// (CR 107.3m); entering without being cast, X is 0 and there are none. All X are made at once (CR 701.7a).
fn make_shapeshifters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(g.obj(item.object).x);
    tokens::create(g, item.controller, &SHAPESHIFTER, x).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, make_shapeshifters, "When this enchantment enters, create X 1/1 colorless Shapeshifter creature tokens with changeling. (They're every creature type.)")],
    statics: &[static_ability(Layer::Ability, your_creature_tokens, has_delayed_ability::<0>, "Creature tokens you control have \"{T}: Add one mana of any color.\"")],
    // The ability the creature tokens have.
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    ..oracle::SPRINGLEAF_PARADE
};

pub static EXTRA: &[&CardDef] = &[&SHAPESHIFTER];
