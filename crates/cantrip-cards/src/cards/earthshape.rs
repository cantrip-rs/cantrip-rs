use cantrip_api::*;
use cantrip_mechanics::{earthbend, effects};
use cantrip_oracle as oracle;

/// "Earthbend 3. Then each creature you control with power less than or equal to that land's power gains hexproof and
/// indestructible until end of turn. You gain hexproof until end of turn." The land's power is read once the counters are on it,
/// as many as were really put there (CR 608.2c, 613.4c), and the land, a creature now, is among the creatures it covers. A
/// creature that enters or shrinks later gains nothing (CR 611.2c). With the land no longer a legal target nothing happens at all
/// (CR 608.2b).
fn earthshape(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    earthbend::effect::<3>(g, item)?;
    if let Target::Object(land) = item.target(0)
        && let Some(most) = g.chars(land).power
    {
        effects::creatures_you_control_where_gain(g, item, &[Keyword::Hexproof, Keyword::Indestructible], |g, id| {
            g.chars(id).power.is_some_and(|power| power <= most)
        });
    }
    g.end_sentence();
    g.add_effect(item.object, item.object, EffectKind::PlayerHexproof, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[earthbend::TARGET], earthshape),
    delayed: &[earthbend::RETURN],
    ..oracle::EARTHSHAPE
};
