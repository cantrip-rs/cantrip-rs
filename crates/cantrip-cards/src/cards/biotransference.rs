use cantrip_api::*;
use cantrip_mechanics::chosen_type::your_creatures_spells_and_cards;
use cantrip_mechanics::triggers::ARTIFACT_SPELL_YOU_CAST;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Creatures you control are artifacts in addition to their other types. The same is true for creature spells you control and
/// creature cards you own that aren't on the battlefield" (CR 205.1b, 611.3a, 613.1d): layer 4 adds the card type artifact and
/// keeps the others, on the objects `your_creatures_spells_and_cards` picks in every zone. A creature spell on the stack is an
/// artifact spell while it is cast, so the trigger below sees it (the ruling: the effect is applied when the spell is cast).
fn add_artifact(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.types = chars.types.with(CardType::Artifact);
}

/// "Whenever you cast an artifact spell, you lose 1 life and create a 2/2 black Necron Warrior artifact creature token" (CR
/// 603.2, 119.3, 111.1): the life is lost first, then the token is made under the controller.
fn lose_1_life_and_create_a_necron_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 1);
    tokens::create(g, item.controller, &tokens::NECRON_WARRIOR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ARTIFACT_SPELL_YOU_CAST,
        lose_1_life_and_create_a_necron_warrior,
        "Whenever you cast an artifact spell, you lose 1 life and create a 2/2 black Necron Warrior artifact creature token.",
    )],
    statics: &[static_ability(
        Layer::Type,
        your_creatures_spells_and_cards,
        add_artifact,
        "Creatures you control are artifacts in addition to their other types. The same is true for creature spells you control and creature cards you own that aren't on the battlefield.",
    )
    .everywhere()],
    ..oracle::BIOTRANSFERENCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::NECRON_WARRIOR];
