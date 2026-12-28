use cantrip_api::*;
use cantrip_mechanics::{damage_target, lands, permanents_with_subtype_you_control, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 green Cat creature token." (CR 111.1)
fn create_a_cat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CAT_GREEN_1_1, 1)?;
    Ok(())
}

/// "Create a 1/1 white Dog creature token." (CR 111.1)
fn create_a_dog(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DOG, 1)?;
    Ok(())
}

/// "Rin and Seri deals damage to any target equal to the number of Dogs you control. You gain life equal to the number of Cats
/// you control." (CR 608.2c, 608.2h): each number is read as its sentence is carried out, the Cats after the damage (a creature
/// dealt lethal damage is still there until the ability has resolved, CR 704.3). Dogs and Cats are permanents of any type with
/// the subtype, both words of this card's text (CR 612.2).
fn bite_and_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let dog = g.words(item.object).subtype(Subtype::Dog);
    let dogs = permanents_with_subtype_you_control(g, you, dog) as u32;
    damage_target(g, item, 0, dogs);
    g.end_sentence();
    let cat = g.words(item.object).subtype(Subtype::Cat);
    let cats = permanents_with_subtype_you_control(g, you, cat) as i32;
    g.gain_life(you, cats);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Dog) }>),
            create_a_cat,
            "Whenever you cast a Dog spell, create a 1/1 green Cat creature token.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Cat) }>),
            create_a_dog,
            "Whenever you cast a Cat spell, create a 1/1 white Dog creature token.",
        ),
        ability(
            cost("{R}{G}{W}, {T}"),
            bite_and_gain,
            "{R}{G}{W}, {T}: Rin and Seri deals damage to any target equal to the number of Dogs you control. You gain life equal to the number of Cats you control.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::RIN_AND_SERI_INSEPARABLE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CAT_GREEN_1_1, &tokens::DOG];
