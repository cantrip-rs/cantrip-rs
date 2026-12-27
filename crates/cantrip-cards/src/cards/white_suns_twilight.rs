use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "You gain X life. Create X 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and 'This token can't block.' If X
/// is 5 or more, destroy all other creatures." (CR 107.3, 608.2c): in order, "all other creatures" being all but the tokens this
/// created, those a replacement effect added included (CR 614.6; the ruling of Chatterfang, 2021-06-18); destroyed together
/// (CR 701.8a). X is the one chosen, whatever was spent.
fn twilight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, item.x as i32);
    g.end_sentence();
    let made = tokens::create(g, item.controller, &tokens::PHYREXIAN_MITE, item.x as u32)?;
    g.end_sentence();
    if item.x < 5 {
        return Ok(());
    }
    let others: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !made.contains(&id))
        .collect();
    g.destroy_all(&others);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], twilight), ..oracle::WHITE_SUNS_TWILIGHT };

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_MITE];
