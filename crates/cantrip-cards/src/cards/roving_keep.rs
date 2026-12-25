use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature gets +2/+0 and gains trample until end of turn. It can attack this turn as though it didn't have defender"
/// (CR 611.2a, 613.4c, 702.19a, 702.3b): two sentences, each a continuous effect from this creature that does nothing once it has
/// left the battlefield (CR 400.7).
fn gets_and_gains_trample_and_can_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets_and_gains(g, item, 2, 0, Keyword::Trample)?;
    g.end_sentence();
    effects::this_can_attack_as_though_it_didnt_have_defender(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{7}"),
        gets_and_gains_trample_and_can_attack,
        "{7}: This creature gets +2/+0 and gains trample until end of turn. It can attack this turn as though it didn't have defender.",
    )],
    ..oracle::ROVING_KEEP
};
