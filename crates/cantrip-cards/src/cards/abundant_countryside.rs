use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 1/1 colorless Shapeshifter creature token with changeling." (CR 111.1, 702.73a).
fn create_a_shapeshifter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SHAPESHIFTER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            TAP,
            add_any_color(1).only_for(ManaRestriction::CREATURE_SPELLS),
            "{T}: Add one mana of any color. Spend this mana only to cast a creature spell.",
        ),
        ability(cost("{6}, {T}"), create_a_shapeshifter, "{6}, {T}: Create a 1/1 colorless Shapeshifter creature token with changeling."),
    ],
    ..oracle::ABUNDANT_COUNTRYSIDE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SHAPESHIFTER];
