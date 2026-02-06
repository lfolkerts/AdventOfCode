
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>

FILE *fptr;

int main()
{// Open a file in read mode
	fptr = fopen("input.txt", "r");
	if(fptr == NULL)
	{
		return 0 ;
	}
	uint16_t pos = 50;
	uint16_t zeros = 0 ;
	size_t len = 8 ;
	char* line = NULL ; 
	ssize_t read = getline(&line, &len, fptr) ;

	while(read > 2)
	{
		int num = atoi(&line[1]) ;
		if(line[0] == 'R')
		{
			num = num - 0 ;
		}	
		else //if (line[1] == 'L')
		{
			num = 0 - num ;
		}
		pos += num + 10000 ;	
		pos %= 100 ;
		if(pos == 0)
		{
			zeros ++ ;
		}
		read = getline(&line, &len, fptr) ;
	}

	printf("Zeros: %d\r\n", zeros) ;

	fclose(fptr);
	return 0 ;
}
