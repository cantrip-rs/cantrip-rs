use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create X tapped 2/1 white and black Inkling creature tokens with flying. If X is 6 or more, destroy all noncreature,
/// nonland permanents." (CR 107.3m, 111.1, 701.8a): two instructions, the tokens first, so what they bring with them is there
/// to be destroyed.
fn blot_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(g.obj(item.object).x);
    tokens::create_tapped(g, item.controller, &tokens::INKLING_2_1, x)?;
    if x >= 6 {
        g.end_sentence();
        let doomed: Vec<ObjectId> = g
            .state()
            .battlefield()
            .iter()
            .copied()
            .filter(|&id| {
                let chars = g.chars(id);
                !chars.is(CardType::Creature) && !chars.is(CardType::Land)
            })
            .collect();
        g.destroy_all(&doomed);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], blot_out), ..oracle::BLOT_OUT_THE_SKY };

pub static EXTRA: &[&CardDef] = &[&tokens::INKLING_2_1];
