.PHONY: db-up db-down migrate prepare seed run check

db-up db-down migrate prepare seed run check:
	@sh dev/local.sh $@
