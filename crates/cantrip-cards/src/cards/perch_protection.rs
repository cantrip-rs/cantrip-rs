use cantrip_api::*;
use cantrip_mechanics::{gift, tokens};
use cantrip_oracle as oracle;

/// "Create four 2/2 blue Bird creature tokens with flying." Then, if the gift was promised (CR 702.174k), all permanents its
/// controller controls phase out together, the new Birds too (CR 702.26b), with whatever is attached to them (CR 702.26g), "and until
/// your next turn, your life total can't change and you gain protection from everything" (CR 119.7, 119.8, 702.16j, 611.2a). "Exile
/// Perch Protection." is its last instruction either way (CR 608.2c). The extra turn was given before any of this (CR 702.174j).
fn protect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    tokens::create(g, you, &tokens::BLUE_BIRD, 4)?;
    g.end_sentence();
    if item.gift.is_some() {
        instruction(g, |g| {
            let permanents = g.permanents_of(you);
            g.phase_out(&permanents);
            g.add_player_effect(you, item.object, EffectKind::LifeTotalCantChange(you), Duration::UntilNextTurnOf(you));
            g.add_player_effect(you, item.object, EffectKind::PlayerProtectionFromEverything, Duration::UntilNextTurnOf(you));
        });
        g.end_sentence();
    }
    g.exile(item.object);
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::BLUE_BIRD];

pub static CARD: CardDef = CardDef {
    spell: spell(&[], protect),
    gift: Some(gift::EXTRA_TURN),
    ..oracle::PERCH_PROTECTION
};
