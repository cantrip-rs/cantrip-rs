use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::statics::{itself, plus_pt};
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

/// "This token gets +2/+2 as long as an artifact entered the battlefield under your control this turn" (CR 613.4c, 603.6a):
/// the token itself, while its controller has had an artifact enter this turn, read from the turn's history, whatever has
/// happened to the artifact since (the ruling) and whether it entered before the token.
fn itself_after_an_artifact_entered(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    itself(q, source, affected, so_far) && history::artifact_entered_under_control_this_turn(q.history(), q.controller(source))
}

/// The 2/2 white Human Knight creature token of The Prydwen.
pub static KNIGHT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    text: "This token gets +2/+2 as long as an artifact entered the battlefield under your control this turn.",
    statics: &[static_ability(Layer::PtModify, itself_after_an_artifact_entered, plus_pt::<2, 2>, "This token gets +2/+2 as long as an artifact entered the battlefield under your control this turn.")],
    ..token!(Human Knight)
};

fn create_a_prydwen_knight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &KNIGHT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_you_control_enters::<{ triggers::ARTIFACT_TYPE }>),
            create_a_prydwen_knight,
            "Whenever another nontoken artifact you control enters, create a 2/2 white Human Knight creature token with \"This token gets +2/+2 as long as an artifact entered the battlefield under your control this turn.\"",
        ),
        crew(2, "Crew 2"),
    ],
    ..oracle::THE_PRYDWEN_STEEL_FLAGSHIP
};

pub static EXTRA: &[&CardDef] = &[&KNIGHT];
