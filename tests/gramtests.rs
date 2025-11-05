use pest::Parser;
use anyhow::anyhow;
use pr4::*;
#[cfg(test)]
mod tests {
    use super::*;
    use pest::iterators::Pair;
    use anyhow::anyhow;

    #[test]
    fn field_test() -> anyhow::Result<()> {
        let mut got = Grammar::parse(Rule::field, "-273.45")?;
        let got = got.next().ok_or_else(|| anyhow!("No pairs"))?;
        assert_eq!(got.as_str(), "-273.45");
        assert_eq!(got.as_span().start(), 0);
        assert_eq!(got.as_span().end(), 7);

        let got = Grammar::parse(Rule::field, "A");
        assert!(got.is_err());
        let got = Grammar::parse(Rule::field, "");
        assert!(got.is_err());
        Ok(())
    }

    #[test]
    fn record_test() -> anyhow::Result<()> {
        let mut got = Grammar::parse(Rule::record, "-273.45,12")?;
        let got: Pair<'_, Rule> = got.next().ok_or_else(|| anyhow!("No pairs"))?;
        assert_eq!(got.as_str(), "-273.45,12");
        assert_eq!(got.as_span().start(), 0);
        assert_eq!(got.as_span().end(), 10);

        let got = Grammar::parse(Rule::record, "");
        assert!(got.is_err());
        Ok(())
    }
    #[test]
    fn file_test_single_record() -> anyhow::Result<()> {
        let got = Grammar::parse(Rule::file, "-273.45,12\n")?.next().ok_or_else(|| anyhow!("No pair"))?;
        assert_eq!(got.as_str(), "-273.45,12\n");
    
        Ok(())
    }
    
    #[test]
    fn file_test_multiple_records() -> anyhow::Result<()> {
        let got = Grammar::parse(Rule::file, "-273.45,12\n-273.45,12\n")?.next().ok_or_else(|| anyhow!("No pair"))?;
        assert_eq!(got.as_str(), "-273.45,12\n-273.45,12\n");
    
        Ok(())
    }
    
    #[test]
    fn file_test_invalid_records() -> anyhow::Result<()> {
        let got = Grammar::parse(Rule::file, "-273.45 12");
        assert!(got.is_err());
    
        let got = Grammar::parse(Rule::file, "-273.45,12");
        assert!(got.is_err());
    
        Ok(())
    }
}
