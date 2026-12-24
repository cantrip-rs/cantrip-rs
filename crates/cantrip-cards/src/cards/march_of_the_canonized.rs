use cantrip_api::*;
use cantrip_mechanics::{devotion, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters, create X 1/1 white Vampire creature tokens with lifelink." (CR 111.1, 107.3): X is the value
/// paid for this enchantment as it was cast, read from the entering permanent.
fn create_x_vampires_with_lifelink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x;
    tokens::create(g, item.controller, &tokens::VAMPIRE_LIFELINK, u32::from(x))?;
    Ok(())
}

/// "If your devotion to white and black is seven or greater" (CR 700.5, 603.4): the mana symbols that are white, black or both among the
/// mana costs of the permanents you control, a {W/B} symbol once. Asked as the upkeep begins and again as the ability resolves; the
/// two colors are words of this enchantment's text (CR 612.2).
fn devotion_to_white_and_black_is_seven_or_greater(q: &dyn Query, asker: &Asker) -> bool {
    let words = q.words(asker.source);
    let colors = ColorSet::of(words.color(Color::White)).with(words.color(Color::Black));
    devotion::devotion_to_colors(q, asker.controller, colors) >= 7
}

/// "Create a 4/3 white and black Vampire Demon creature token with flying." (CR 111.1)
fn create_a_vampire_demon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::VAMPIRE_DEMON, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_x_vampires_with_lifelink,
            "When this enchantment enters, create X 1/1 white Vampire creature tokens with lifelink.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            create_a_vampire_demon,
            "At the beginning of your upkeep, if your devotion to white and black is seven or greater, create a 4/3 white and black Vampire Demon creature token with flying.",
        )
        .condition(devotion_to_white_and_black_is_seven_or_greater),
    ],
    ..oracle::MARCH_OF_THE_CANONIZED
};

pub static EXTRA: &[&CardDef] = &[&tokens::VAMPIRE_LIFELINK, &tokens::VAMPIRE_DEMON];
