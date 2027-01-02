use cantrip_api::*;
use cantrip_mechanics::{effects, statics, tokens};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on King Darien and create a 1/1 white Soldier creature token." (CR 122.1, 701.7a). The counter goes
/// on him only if he is still on the battlefield as this resolves (CR 400.7); the token is made either way (CR 609.3).
fn counter_and_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    tokens::create_a_soldier(g, item)
}

/// "Creature tokens you control gain hexproof and indestructible until end of turn." (CR 702.11b, 702.12b, 611.2c): the creature
/// tokens you control as this resolves; one created later in the turn gains nothing.
fn protect_creature_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tokens: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.obj(id).token && g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for token in tokens {
            effects::gain_hexproof_and_indestructible_until_end_of_turn(g, item.object, token);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}{G}{W}"),
            counter_and_soldier,
            "{3}{G}{W}: Put a +1/+1 counter on King Darien and create a 1/1 white Soldier creature token.",
        ),
        ability(
            SACRIFICE_THIS,
            protect_creature_tokens,
            "Sacrifice King Darien: Creature tokens you control gain hexproof and indestructible until end of turn.",
        ),
    ],
    statics: &[static_ability(Layer::PtModify, statics::other_creatures_you_control, statics::plus_pt::<1, 1>, "Other creatures you control get +1/+1.")],
    ..oracle::KING_DARIEN_XLVIII
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
