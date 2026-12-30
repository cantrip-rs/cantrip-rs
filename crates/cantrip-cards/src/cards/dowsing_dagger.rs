use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 0/2 green Plant creature token with defender (CR 111.4, 702.3).
static DEFENDING_PLANT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Defender]),
    ..token!(Plant)
};

const TRANSFORM: Question = Question::new("TransformDowsingDagger", "transform Dowsing Dagger?", "It becomes Lost Vale", "Transform", "Don't transform");

/// "When this Equipment enters, target opponent creates two 0/2 green Plant creature tokens with defender." (CR 111.2)
fn opponent_creates_plants(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create(g, opponent, &DEFENDING_PLANT, 2)?;
    Ok(())
}

/// "You may transform this Equipment." (CR 701.27a, 701.27g): nothing if it has left or has transformed since.
fn may_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&TRANSFORM))? {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

/// "(Transforms from Dowsing Dagger.) {T}: Add three mana of any one color." (CR 712.2, 605.1a)
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_any_color(3), "{T}: Add three mana of any one color.")],
    ..oracle::LOST_VALE
};

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<2, 1>, "Equipped creature gets +2/+1.")],
    abilities: &[
        triggered(triggers::THIS_ENTERS, opponent_creates_plants, "When this Equipment enters, target opponent creates two 0/2 green Plant creature tokens with defender.")
            .targets(&[targets::OPPONENT]),
        triggered(triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, may_transform, "Whenever equipped creature deals combat damage to a player, you may transform this Equipment."),
        equip(mana("{2}"), "Equip {2}"),
    ],
    back: Some(&BACK),
    ..oracle::DOWSING_DAGGER
};

pub static EXTRA: &[&CardDef] = &[&DEFENDING_PLANT];
