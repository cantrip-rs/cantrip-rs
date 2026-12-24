use cantrip_api::*;
use cantrip_mechanics::tokens::{self, BEAR};
use cantrip_oracle as oracle;

/// "This land enters tapped unless you control a legendary green creature." (CR 614.1d, 614.12): read on the battlefield as it is
/// while the land enters, so one entering at the same time is not counted. The color is read through the words of the land's text
/// (CR 612.2).
fn enters_tapped_unless_you_control_a_legendary_green_creature(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let green = g.words(entering.object).color(Color::Green);
    let controls_one = g.permanents_of(entering.controller).into_iter().any(|id| {
        let chars = g.chars(id);
        g.obj(id).became.is_none() && chars.is(CardType::Creature) && chars.supertypes.legendary && chars.colors.has(green)
    });
    if !controls_one {
        entering.tapped = true;
    }
    Ok(())
}

/// "Create a 2/2 green Bear creature token, then mill three cards." (CR 111.1, 701.17a, 608.2c)
fn bear_then_mill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BEAR, 1)?;
    g.mill(item.controller, 3);
    Ok(())
}

/// Melds with Titania, Voice of Gaea into Titania, Gaea Incarnate (CR 713.1a): the content's `meld`, which Titania's ability
/// carries out.
pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped_unless_you_control_a_legendary_green_creature),
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        ability(cost("{2}{G}{G}, {T}"), bear_then_mill, "{2}{G}{G}, {T}: Create a 2/2 green Bear creature token, then mill three cards. Activate only as a sorcery.").sorcery_speed(),
    ],
    meld: Some(Meld { with: "Titania, Voice of Gaea", into: &super::titania_voice_of_gaea::GAEA_INCARNATE }),
    ..oracle::ARGOTH_SANCTUM_OF_NATURE
};

pub static EXTRA: &[&CardDef] = &[&BEAR];
