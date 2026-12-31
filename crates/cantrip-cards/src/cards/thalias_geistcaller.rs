use cantrip_api::*;
use cantrip_mechanics::{effects, lands, offering, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell from your graveyard, create a 1/1 white Spirit creature token with flying" (CR 111.1): one token of
/// this ability's controller for each trigger, the spell cast from their own graveyard (`triggers::you_cast_a_spell_from_your_graveyard`).
fn a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_from_your_graveyard),
            a_spirit,
            "Whenever you cast a spell from your graveyard, create a 1/1 white Spirit creature token with flying.",
        ),
        // "Sacrifice a Spirit: This creature gains indestructible until end of turn." (CR 702.12b, 701.21a): any Spirit you control.
        ability(sacrifice(1, offering::of_subtype::<{ lands::sub(Subtype::Spirit) }>), effects::this_gains_indestructible, "Sacrifice a Spirit: This creature gains indestructible until end of turn."),
    ],
    ..oracle::THALIAS_GEISTCALLER
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
