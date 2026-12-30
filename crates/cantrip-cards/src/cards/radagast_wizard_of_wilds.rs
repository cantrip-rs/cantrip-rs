use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

const WARD: AbilityDef = triggers::ward::<1>("Ward {1} (Whenever this permanent becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)");

/// "Create a 2/2 blue Bird creature token with flying." (CR 111.1).
fn create_a_blue_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BLUE_BIRD, 1)?;
    Ok(())
}

static BEAST_OR_BIRD: ModalDef = modes(&[
    mode(tokens::create_a_3_3_beast, "Create a 3/3 green Beast creature token."),
    mode(create_a_blue_bird, "Create a 2/2 blue Bird creature token with flying."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        WARD,
        modal_triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_with_mana_value_at_least::<5>),
            &BEAST_OR_BIRD,
            "Whenever you cast a spell with mana value 5 or greater, choose one \u{2014}\n\u{2022} Create a 3/3 green Beast creature token.\n\u{2022} Create a 2/2 blue Bird creature token with flying.",
        ),
    ],
    delayed: &[WARD],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_either_subtype::<{ lands::sub(Subtype::Beast) }, { lands::sub(Subtype::Bird) }>,
        statics::grant_delayed_ability,
        "Beasts and Birds you control have ward {1}.",
    )],
    ..oracle::RADAGAST_WIZARD_OF_WILDS
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3, &tokens::BLUE_BIRD];
